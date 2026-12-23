#!/bin/sh
set -eu

backend_dir=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
env_file="$backend_dir/.env"
state_dir="$backend_dir/connections/google/.state"
package='workspace-mcp==2.10.2'

umask 077
export UV_CACHE_DIR="${UV_CACHE_DIR:-$backend_dir/.cache/uv}"

auth_script="$backend_dir/connections/google/workspace_auth.py"

if [ "${1:-}" = --connect ] || [ "${1:-}" = --auto-connect ]; then
    export FASTMCP_LOG_LEVEL="${FASTMCP_LOG_LEVEL:-WARNING}"
    if [ "${1:-}" = --auto-connect ]; then
        exec uv run --no-project --with "$package" -- python "$auth_script" connect --auto
    fi
    exec uv run --no-project --with "$package" -- python "$auth_script" connect
fi

if [ ! -r "$env_file" ]; then
    printf '%s\n' 'Google Workspace MCP requires backend/.env.' >&2
    exit 1
fi

export WORKSPACE_MCP_CREDENTIALS_DIR="$state_dir/credentials"
export WORKSPACE_MCP_LOG_DIR="$state_dir/logs"
export FASTMCP_HOME="$state_dir/fastmcp"
export WORKSPACE_MCP_HOST=127.0.0.1
export WORKSPACE_MCP_BASE_URI=http://localhost
export WORKSPACE_MCP_PORT=8000
export PORT="$WORKSPACE_MCP_PORT"
export GOOGLE_OAUTH_REDIRECT_URI="${WORKSPACE_MCP_BASE_URI}:${PORT}/oauth2callback"
export MCP_ENABLE_OAUTH21=true
export OAUTHLIB_INSECURE_TRANSPORT=1

exec uv run --no-project --env-file "$env_file" --with "$package" -- sh -ec '
    export GOOGLE_OAUTH_CLIENT_ID="${GOOGLE_OAUTH_CLIENT_ID:-${CLIENT_ID:-}}"
    export GOOGLE_OAUTH_CLIENT_SECRET="${GOOGLE_OAUTH_CLIENT_SECRET:-${SECRET_KEY:-}}"

    if [ -z "$GOOGLE_OAUTH_CLIENT_ID" ] || [ -z "$GOOGLE_OAUTH_CLIENT_SECRET" ]; then
        printf "%s\n" "Set CLIENT_ID and SECRET_KEY in backend/.env." >&2
        exit 1
    fi

    unset CLIENT_ID SECRET_KEY
    exec workspace-mcp --tool-tier core "$@" --transport streamable-http
' sh "$@"
