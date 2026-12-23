#!/usr/bin/env python3
"""SQLite-backed Workspace MCP login.

The FastMCP OAuth client keeps its dynamic client registration ("login
details") and access/refresh tokens in an encrypted SQLite database. Later
runs refresh the saved session without opening the browser, so the desktop app
can reconnect on startup.

Commands:
    connect [--auto]   connect to the MCP server and list its tools
    status             print saved login metadata (never tokens)
    migrate            copy workspace-cli's legacy file-store tokens into SQLite
"""

from __future__ import annotations

import argparse
import asyncio
import json
import logging
import os
import sqlite3
import sys
import time
from collections.abc import Iterator, Mapping, Sequence
from contextlib import contextmanager
from pathlib import Path
from typing import Any

from cryptography.fernet import Fernet

BACKEND_DIR = Path(__file__).resolve().parents[2]
DEFAULT_STATE_DIR = BACKEND_DIR / "connections" / "google" / ".state"
DEFAULT_DB_PATH = DEFAULT_STATE_DIR / "workspace_mcp.sqlite3"
DEFAULT_URL = "http://localhost:8000/mcp"

EXIT_LOGIN_REQUIRED = 3

TOKEN_COLLECTION = "mcp-oauth-token"
CLIENT_INFO_COLLECTION = "mcp-oauth-client-info"
TOKEN_EXPIRY_COLLECTION = "mcp-oauth-token-expiry"

_COLLECTION_SUFFIXES = {
    TOKEN_COLLECTION: "/tokens",
    CLIENT_INFO_COLLECTION: "/client_info",
    TOKEN_EXPIRY_COLLECTION: "/token_expiry",
}

_SCHEMA = """
CREATE TABLE IF NOT EXISTS workspace_mcp_login (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    provider TEXT NOT NULL DEFAULT 'google',
    server_url TEXT NOT NULL UNIQUE,
    account_email TEXT,
    client_info_enc BLOB,
    access_token_enc BLOB,
    refresh_token_enc BLOB,
    token_type TEXT,
    scope TEXT,
    expires_in INTEGER,
    expires_at REAL,
    bound_issuer TEXT,
    bound_client_id TEXT,
    extra_enc BLOB,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);
CREATE TABLE IF NOT EXISTS workspace_mcp_kv (
    collection TEXT NOT NULL,
    key TEXT NOT NULL,
    value_enc BLOB,
    expires_at REAL,
    updated_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    PRIMARY KEY (collection, key)
);
"""


def _load_or_create_key(path: Path) -> bytes:
    try:
        return path.read_bytes().strip()
    except FileNotFoundError:
        path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
        key = Fernet.generate_key()
        try:
            fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
        except FileExistsError:
            return path.read_bytes().strip()
        with os.fdopen(fd, "wb") as handle:
            handle.write(key)
        return key


class SQLiteTokenStore:
    """AsyncKeyValue-compatible store used directly by FastMCP's OAuth client.

    OAuth client info, access/refresh tokens and token expiry live in explicit
    columns of ``workspace_mcp_login``. Values are encrypted with a Fernet key
    stored beside the database (mode 0600). Unknown collections fall back to a
    generic key/value table so the store still satisfies the full protocol.
    """

    def __init__(self, db_path: Path | str | None = None, key_path: Path | str | None = None):
        base = Path(os.environ.get("WORKSPACE_MCP_DB_PATH", DEFAULT_DB_PATH))
        self.db_path = Path(db_path) if db_path is not None else base
        default_key = Path(str(self.db_path) + ".key")
        self.key_path = (
            Path(key_path)
            if key_path is not None
            else Path(os.environ.get("WORKSPACE_MCP_DB_KEY_PATH", default_key))
        )
        self._fernet: Fernet | None = None

    @contextmanager
    def _db(self, *, write: bool) -> Iterator[sqlite3.Connection | None]:
        if not write and not self.db_path.exists():
            yield None
            return
        if write:
            self.db_path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
        conn = sqlite3.connect(self.db_path)
        conn.row_factory = sqlite3.Row
        try:
            if write:
                conn.executescript(_SCHEMA)
            yield conn
            if write:
                conn.commit()
        except BaseException:
            conn.rollback()
            raise
        finally:
            conn.close()

    def _cipher(self) -> Fernet:
        if self._fernet is None:
            self._fernet = Fernet(_load_or_create_key(self.key_path))
        return self._fernet

    def _encrypt_text(self, text: str) -> bytes:
        return self._cipher().encrypt(text.encode("utf-8"))

    def _decrypt_text(self, blob: bytes | memoryview) -> str:
        return self._cipher().decrypt(bytes(blob)).decode("utf-8")

    def _encrypt_json(self, value: Any) -> bytes:
        payload = json.dumps(value, separators=(",", ":")).encode("utf-8")
        return self._cipher().encrypt(payload)

    def _decrypt_json(self, blob: bytes | memoryview) -> Any:
        return json.loads(self._cipher().decrypt(bytes(blob)))

    @staticmethod
    def _server_url(key: str, suffix: str) -> str | None:
        if not key.endswith(suffix):
            return None
        url = key[: -len(suffix)]
        return url or None

    def _token_from_row(self, row: sqlite3.Row) -> dict[str, Any]:
        data: dict[str, Any] = {
            "access_token": (
                self._decrypt_text(row["access_token_enc"])
                if row["access_token_enc"]
                else ""
            )
        }
        if row["refresh_token_enc"]:
            data["refresh_token"] = self._decrypt_text(row["refresh_token_enc"])
        for column in ("token_type", "scope", "expires_in", "bound_issuer", "bound_client_id"):
            if row[column] is not None:
                data[column] = row[column]
        if row["extra_enc"]:
            data.update(self._decrypt_json(row["extra_enc"]))
        return data

    def _clear_columns(self, server_url: str, columns: Sequence[str]) -> bool:
        with self._db(write=False) as conn:
            if conn is None:
                return False
            exists = conn.execute(
                "SELECT 1 FROM workspace_mcp_login WHERE server_url = ?", (server_url,)
            ).fetchone()
        if exists is None:
            return False
        assignments = ", ".join(f"{column} = NULL" for column in columns)
        with self._db(write=True) as conn:
            assert conn is not None
            conn.execute(
                f"UPDATE workspace_mcp_login SET {assignments}, "
                "updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now') "
                "WHERE server_url = ?",
                (server_url,),
            )
            conn.execute(
                "DELETE FROM workspace_mcp_login WHERE server_url = ? "
                "AND client_info_enc IS NULL AND access_token_enc IS NULL "
                "AND refresh_token_enc IS NULL AND expires_at IS NULL",
                (server_url,),
            )
        return True

    # --- AsyncKeyValue protocol -------------------------------------------------

    async def get(self, key: str, *, collection: str | None = None) -> dict[str, Any] | None:
        collection = collection or "default"
        suffix = _COLLECTION_SUFFIXES.get(collection)
        if suffix is None:
            return await self._get_kv(collection, key)
        server_url = self._server_url(key, suffix)
        if server_url is None:
            return await self._get_kv(collection, key)
        with self._db(write=False) as conn:
            if conn is None:
                return None
            row = conn.execute(
                "SELECT * FROM workspace_mcp_login WHERE server_url = ?", (server_url,)
            ).fetchone()
            if row is None:
                return None
            if collection == TOKEN_COLLECTION:
                if row["access_token_enc"] is None and row["refresh_token_enc"] is None:
                    return None
                return self._token_from_row(row)
            if collection == CLIENT_INFO_COLLECTION:
                if row["client_info_enc"] is None:
                    return None
                return self._decrypt_json(row["client_info_enc"])
            if row["expires_at"] is None:
                return None
            return {"expires_at": float(row["expires_at"])}

    async def _get_kv(self, collection: str, key: str) -> dict[str, Any] | None:
        with self._db(write=False) as conn:
            if conn is None:
                return None
            row = conn.execute(
                "SELECT value_enc, expires_at FROM workspace_mcp_kv "
                "WHERE collection = ? AND key = ?",
                (collection, key),
            ).fetchone()
            if row is None:
                return None
            if row["expires_at"] is not None and row["expires_at"] <= time.time():
                await self.delete(key, collection=collection)
                return None
            return self._decrypt_json(row["value_enc"])

    async def put(
        self,
        key: str,
        value: Mapping[str, Any],
        *,
        collection: str | None = None,
        ttl: float | None = None,
    ) -> None:
        collection = collection or "default"
        suffix = _COLLECTION_SUFFIXES.get(collection)
        server_url = self._server_url(key, suffix) if suffix is not None else None

        if collection == TOKEN_COLLECTION and server_url is not None:
            fields = dict(value)
            refresh = fields.pop("refresh_token", None)
            access = fields.pop("access_token", None)
            token_type = fields.pop("token_type", None)
            scope = fields.pop("scope", None)
            expires_in = fields.pop("expires_in", None)
            bound_issuer = fields.pop("bound_issuer", None)
            bound_client_id = fields.pop("bound_client_id", None)
            extra = self._encrypt_json(fields) if fields else None
            access_enc = self._encrypt_text(access) if access else None
            refresh_enc = self._encrypt_text(refresh) if refresh else None
            with self._db(write=True) as conn:
                assert conn is not None
                conn.execute(
                    "INSERT INTO workspace_mcp_login "
                    "(provider, server_url, access_token_enc, refresh_token_enc, token_type, "
                    "scope, expires_in, bound_issuer, bound_client_id, extra_enc, updated_at) "
                    "VALUES ('google', ?, ?, ?, ?, ?, ?, ?, ?, ?, "
                    "strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) "
                    "ON CONFLICT(server_url) DO UPDATE SET "
                    "access_token_enc = excluded.access_token_enc, "
                    "refresh_token_enc = COALESCE(excluded.refresh_token_enc, "
                    "workspace_mcp_login.refresh_token_enc), "
                    "token_type = excluded.token_type, scope = excluded.scope, "
                    "expires_in = excluded.expires_in, bound_issuer = excluded.bound_issuer, "
                    "bound_client_id = excluded.bound_client_id, extra_enc = excluded.extra_enc, "
                    "updated_at = excluded.updated_at",
                    (
                        server_url,
                        access_enc,
                        refresh_enc,
                        token_type,
                        scope,
                        expires_in,
                        bound_issuer,
                        bound_client_id,
                        extra,
                    ),
                )
            return

        if collection == CLIENT_INFO_COLLECTION and server_url is not None:
            blob = self._encrypt_json(dict(value))
            with self._db(write=True) as conn:
                assert conn is not None
                conn.execute(
                    "INSERT INTO workspace_mcp_login "
                    "(provider, server_url, client_info_enc, updated_at) "
                    "VALUES ('google', ?, ?, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) "
                    "ON CONFLICT(server_url) DO UPDATE SET "
                    "client_info_enc = excluded.client_info_enc, "
                    "updated_at = excluded.updated_at",
                    (server_url, blob),
                )
            return

        if collection == TOKEN_EXPIRY_COLLECTION and server_url is not None:
            expires_at = value.get("expires_at")
            if not isinstance(expires_at, (int, float)):
                raise ValueError("token expiry value must contain numeric expires_at")
            with self._db(write=True) as conn:
                assert conn is not None
                conn.execute(
                    "INSERT INTO workspace_mcp_login "
                    "(provider, server_url, expires_at, updated_at) "
                    "VALUES ('google', ?, ?, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) "
                    "ON CONFLICT(server_url) DO UPDATE SET "
                    "expires_at = excluded.expires_at, updated_at = excluded.updated_at",
                    (server_url, float(expires_at)),
                )
            return

        expires_at = time.time() + float(ttl) if ttl is not None else None
        blob = self._encrypt_json(dict(value))
        with self._db(write=True) as conn:
            assert conn is not None
            conn.execute(
                "INSERT INTO workspace_mcp_kv (collection, key, value_enc, expires_at, updated_at) "
                "VALUES (?, ?, ?, ?, strftime('%Y-%m-%dT%H:%M:%fZ', 'now')) "
                "ON CONFLICT(collection, key) DO UPDATE SET "
                "value_enc = excluded.value_enc, expires_at = excluded.expires_at, "
                "updated_at = excluded.updated_at",
                (collection, key, blob, expires_at),
            )

    async def delete(self, key: str, *, collection: str | None = None) -> bool:
        collection = collection or "default"
        suffix = _COLLECTION_SUFFIXES.get(collection)
        if suffix is None:
            return await self._delete_kv(collection, key)
        server_url = self._server_url(key, suffix)
        if server_url is None:
            return await self._delete_kv(collection, key)
        if collection == TOKEN_COLLECTION:
            return self._clear_columns(
                server_url,
                (
                    "access_token_enc",
                    "refresh_token_enc",
                    "token_type",
                    "scope",
                    "expires_in",
                    "bound_issuer",
                    "bound_client_id",
                    "extra_enc",
                ),
            )
        if collection == CLIENT_INFO_COLLECTION:
            return self._clear_columns(server_url, ("client_info_enc",))
        return self._clear_columns(server_url, ("expires_at",))

    async def _delete_kv(self, collection: str, key: str) -> bool:
        with self._db(write=False) as conn:
            if conn is None:
                return False
            exists = conn.execute(
                "SELECT 1 FROM workspace_mcp_kv WHERE collection = ? AND key = ?",
                (collection, key),
            ).fetchone()
        if exists is None:
            return False
        with self._db(write=True) as conn:
            assert conn is not None
            conn.execute(
                "DELETE FROM workspace_mcp_kv WHERE collection = ? AND key = ?",
                (collection, key),
            )
        return True

    async def ttl(
        self, key: str, *, collection: str | None = None
    ) -> tuple[dict[str, Any] | None, float | None]:
        collection = collection or "default"
        if collection in _COLLECTION_SUFFIXES:
            return await self.get(key, collection=collection), None
        with self._db(write=False) as conn:
            if conn is None:
                return None, None
            row = conn.execute(
                "SELECT value_enc, expires_at FROM workspace_mcp_kv "
                "WHERE collection = ? AND key = ?",
                (collection, key),
            ).fetchone()
            if row is None:
                return None, None
            value = self._decrypt_json(row["value_enc"])
            if row["expires_at"] is None:
                return value, None
            remaining = float(row["expires_at"]) - time.time()
            if remaining <= 0:
                await self.delete(key, collection=collection)
                return None, None
            return value, remaining

    async def get_many(
        self, keys: Sequence[str], *, collection: str | None = None
    ) -> list[dict[str, Any] | None]:
        return [await self.get(key, collection=collection) for key in keys]

    async def ttl_many(
        self, keys: Sequence[str], *, collection: str | None = None
    ) -> list[tuple[dict[str, Any] | None, float | None]]:
        return [await self.ttl(key, collection=collection) for key in keys]

    async def put_many(
        self,
        keys: Sequence[str],
        values: Sequence[Mapping[str, Any]],
        *,
        collection: str | None = None,
        ttl: float | None = None,
    ) -> None:
        for key, value in zip(keys, values, strict=True):
            await self.put(key, value, collection=collection, ttl=ttl)

    async def delete_many(self, keys: Sequence[str], *, collection: str | None = None) -> int:
        return sum(1 for key in keys if await self.delete(key, collection=collection))

    async def __aenter__(self) -> SQLiteTokenStore:
        return self

    async def __aexit__(self, *_exc: object) -> bool:
        return False

    # --- Convenience helpers ----------------------------------------------------

    def has_saved_login(self, server_url: str = DEFAULT_URL) -> bool:
        with self._db(write=False) as conn:
            if conn is None:
                return False
            try:
                row = conn.execute(
                    "SELECT client_info_enc, refresh_token_enc FROM workspace_mcp_login "
                    "WHERE server_url = ?",
                    (server_url,),
                ).fetchone()
            except sqlite3.Error:
                return False
            return bool(row and row["client_info_enc"] and row["refresh_token_enc"])

    def describe(self, server_url: str = DEFAULT_URL) -> dict[str, Any] | None:
        with self._db(write=False) as conn:
            if conn is None:
                return None
            try:
                row = conn.execute(
                    "SELECT * FROM workspace_mcp_login WHERE server_url = ?", (server_url,)
                ).fetchone()
            except sqlite3.Error:
                return None
        if row is None:
            return None
        client = self._decrypt_json(row["client_info_enc"]) if row["client_info_enc"] else {}
        return {
            "provider": row["provider"],
            "server_url": row["server_url"],
            "account_email": row["account_email"],
            "client_id": client.get("client_id"),
            "client_name": client.get("client_name"),
            "redirect_uris": client.get("redirect_uris"),
            "scope": row["scope"] or client.get("scope"),
            "bound_issuer": row["bound_issuer"],
            "expires_at": row["expires_at"],
            "has_access_token": bool(row["access_token_enc"]),
            "has_refresh_token": bool(row["refresh_token_enc"]),
            "updated_at": row["updated_at"],
        }


class LoginRequired(Exception):
    """Raised when an unattended connect would need the browser."""


def _is_login_required(exc: BaseException, seen: set[int] | None = None) -> bool:
    seen = seen or set()
    if id(exc) in seen:
        return False
    seen.add(id(exc))
    if isinstance(exc, LoginRequired):
        return True
    if isinstance(exc, BaseExceptionGroup) and any(
        _is_login_required(inner, seen) for inner in exc.exceptions
    ):
        return True
    return any(
        _is_login_required(linked, seen)
        for linked in (exc.__cause__, exc.__context__)
        if linked is not None
    )


def _build_oauth(url: str, store: SQLiteTokenStore, *, auto: bool):
    from fastmcp.client.auth import OAuth

    if auto:

        class AutoOAuth(OAuth):
            async def redirect_handler(self, authorization_url: str) -> None:
                raise LoginRequired("browser sign-in required")

        return AutoOAuth(mcp_url=url, token_storage=store)
    return OAuth(mcp_url=url, token_storage=store)


async def migrate_legacy_file_store(
    store: SQLiteTokenStore, url: str = DEFAULT_URL
) -> bool:
    if store.has_saved_login(url):
        return False
    legacy_root = Path.home() / ".workspace-mcp" / "cli-tokens"
    if not (legacy_root / TOKEN_COLLECTION).exists():
        return False
    try:
        from core.cli import _get_token_storage
        from fastmcp.client.auth.oauth import TokenStorageAdapter
    except Exception:
        return False
    try:
        legacy = TokenStorageAdapter(
            async_key_value=_get_token_storage(), server_url=url
        )
        tokens = await legacy.get_tokens()
        client_info = await legacy.get_client_info()
        if tokens is None or client_info is None or not tokens.refresh_token:
            return False
        expiry = await legacy.get_token_expiry()
        current = TokenStorageAdapter(async_key_value=store, server_url=url)
        await current.set_client_info(client_info)
        await current.set_tokens(tokens)
        if expiry is not None:
            await store.put(
                current._get_token_expiry_cache_key(),
                {"expires_at": expiry},
                collection=TOKEN_EXPIRY_COLLECTION,
            )
    except Exception:
        return False
    return True


async def connect(url: str, *, auto: bool) -> int:
    from fastmcp import Client

    if auto:
        # Unattended startup falls back to the Connect button on token issues;
        # keep the MCP SDK's refresh failure traceback out of the app log.
        logging.getLogger("mcp").setLevel(logging.CRITICAL)

    store = SQLiteTokenStore()
    if not store.has_saved_login(url):
        await migrate_legacy_file_store(store, url)
    if auto and not store.has_saved_login(url):
        print("No saved Workspace MCP login.", file=sys.stderr)
        return EXIT_LOGIN_REQUIRED

    oauth = _build_oauth(url, store, auto=auto)
    try:
        async with Client(url, auth=oauth) as client:
            tools = await client.list_tools()
    except BaseException as exc:
        if auto and _is_login_required(exc):
            print("Saved Workspace MCP login needs renewal.", file=sys.stderr)
            return EXIT_LOGIN_REQUIRED
        if isinstance(exc, (KeyboardInterrupt, SystemExit)):
            raise
        print(
            f"Error: failed to list tools ({type(exc).__name__}): {exc}",
            file=sys.stderr,
        )
        return 1

    for tool in tools:
        description = (tool.description or "").split("\n")[0]
        print(f"  {tool.name:40s} {description}")
    print(f"\n{len(tools)} tools available")
    return 0


def status(url: str) -> int:
    info = SQLiteTokenStore().describe(url)
    if info is None:
        print("No saved Workspace MCP login.")
        return EXIT_LOGIN_REQUIRED
    print(json.dumps(info, indent=2, sort_keys=True))
    return 0


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        prog="workspace-auth",
        description="SQLite-backed login for the local Workspace MCP server",
    )
    parser.add_argument(
        "--url",
        default=os.environ.get("WORKSPACE_MCP_URL", DEFAULT_URL),
        help=f"MCP server URL (default: {DEFAULT_URL})",
    )
    commands = parser.add_subparsers(dest="command", required=True)
    connect_parser = commands.add_parser("connect", help="connect and persist login")
    connect_parser.add_argument(
        "--auto",
        action="store_true",
        help="fail with exit 3 instead of opening the browser",
    )
    commands.add_parser("status", help="print saved login metadata")
    commands.add_parser("migrate", help="import legacy workspace-cli tokens")

    args = parser.parse_args(argv)
    if args.command == "connect":
        return asyncio.run(connect(args.url, auto=args.auto))
    if args.command == "status":
        return status(args.url)
    migrated = asyncio.run(migrate_legacy_file_store(SQLiteTokenStore(), args.url))
    if not migrated:
        print("No legacy Workspace MCP login to migrate.")
        return EXIT_LOGIN_REQUIRED
    print("Migrated legacy Workspace MCP login into SQLite.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
