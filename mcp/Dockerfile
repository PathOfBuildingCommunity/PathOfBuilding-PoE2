# Path of Building (PoE2) MCP server
# Build from the repository root:
#   docker build -f mcp/Dockerfile -t pob-mcp .
#
# Base: the upstream PoB test image (Alpine + LuaJIT + lua-utf8), so the engine
# runs exactly as it does in the project's own test suite.
FROM ghcr.io/pathofbuildingcommunity/pathofbuilding-tests:latest

# Optional extra CA certificates (antivirus TLS scanning / corporate proxy), see mcp/certs/README.md
COPY mcp/certs/ /tmp/extra-certs/
RUN for c in /tmp/extra-certs/*.crt; do [ -f "$c" ] && cat "$c" >> /etc/ssl/certs/ca-certificates.crt; done; true
ENV SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt

# The MCP server is standard-library Python only (mcp/minimcp.py) — no pip packages
RUN apk add --no-cache python3

WORKDIR /app
# Only what the headless engine needs (see mcp/Dockerfile.dockerignore)
COPY src ./src
COPY runtime/lua ./runtime/lua
COPY mcp ./mcp

ENV POB_SRC_DIR=/app/src \
    POB_BRIDGE=/app/mcp/lua/bridge.lua \
    POB_BUILDS_DIR=/builds \
    PYTHONUNBUFFERED=1

VOLUME ["/builds"]
ENTRYPOINT ["python3", "/app/mcp/server.py"]
