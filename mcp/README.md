# Path of Building (PoE2) — MCP server

Full documentation lives in **[docs-AI/project/mcp-server.md](../docs-AI/project/mcp-server.md)** (docs-AI is the project's source of truth).

Quick start (from the repo root, with Docker Desktop running):

```bash
docker compose -f mcp/docker-compose.yml build
docker compose -f mcp/docker-compose.yml run --rm selftest   # expect: SELFTEST PASSED
```

Then open the repo in Claude Code and approve the `pob` MCP server (`.mcp.json`).
