# Google Workspace MCP

With `uv` installed, click **Connect** on the Google Workspace card in the desktop app. The app starts the local server if needed and opens browser sign-in. The OAuth client registration and tokens (including the refresh token) are saved in `.state/workspace_mcp.sqlite3`, encrypted with the key in `.state/workspace_mcp.sqlite3.key`. Later app launches reconnect automatically from that saved login without opening the browser; **Connect** is only needed the first time or after access is revoked. You can also start the server from the workspace root.

```sh
sh backend/connections/google/start.sh
```

The launcher reads `CLIENT_ID` and `SECRET_KEY` from `backend/.env` and passes them to Google Workspace MCP as OAuth credentials. The server listens on loopback and exposes Streamable HTTP at `http://localhost:8000/mcp`.

In Google Cloud, use a Web application OAuth client with `http://localhost:8000/oauth2callback` as an authorized redirect URI. Enable the APIs for the services you want to connect. If the consent screen is in Testing mode, add your Google account as a test user. [Workspace MCP setup guide](https://workspacemcp.com/quick-start)

Point an OAuth-capable MCP client at the MCP URL and approve Google access in your browser. You can also start that flow in a second terminal.

```sh
sh backend/connections/google/start.sh --connect
```

The server defaults to the core tool tier. To limit it to specific Google services or read-only access, pass the upstream options to the launcher.

```sh
sh backend/connections/google/start.sh --tools drive calendar --read-only
```

Check server health with `curl -f http://localhost:8000/health`. Local server credentials and logs are stored in `.state/` under this folder.
