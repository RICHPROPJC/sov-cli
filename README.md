# sov-cli team

Personal snapshot of Chau’s local **sov** tooling as **one** GitHub tree:

| Path | Version | Role |
|------|---------|------|
| repo root | **sov-cli 2.1.0** | Agent adapter CLI (search, read, vision/compute proxies, agent, Rust MCP, …) |
| [`sov-data-cli/`](./sov-data-cli/) | **sov-data-cli 0.1.0** | Data plane (video/doc/crawl/spider/memory, Qdrant, dashboard `serve`) |

This is **not** a polished product release. Some routes are stale vs seats that run today. Defaults are **localhost + env** — nothing here should require a specific home directory, Tailscale IP, or password wrapper.

> Earlier public stub (0.1.0 mock `example.com`) on this repo is superseded. History kept; no force-push. A standalone mirror may still exist at [RICHPROPJC/sov-data-cli](https://github.com/RICHPROPJC/sov-data-cli); **this monorepo is the team tree**.

## How they run together

Verified pattern (2026-12-05), rewritten for localhost:

1. **Qdrant** on host ports `:6333` / `:6334`
2. **`sov-data-cli serve --port 3002`** → REST + dashboard (HTTP 200 when up)
3. **`sov-cli mcp --http 3100`** → HTTP MCP façade agents attach to, with `QDRANT_URL` / `SOVA_API_HOST` set; working directory often the data-cli tree so relative data paths resolve
4. Optional Python FastMCP: `sov_mcp_server.py` and `sov-data-cli/sov_data_mcp_server.py`

Full write-up: **[docs/TEAM_RUNTIME.md](./docs/TEAM_RUNTIME.md)**. Compose sketch: **[docker-compose.team.yml](./docker-compose.team.yml)**.

```
SearXNG :8889  ──►  sov-cli search / data-cli harvest
LLM seats      ──►  ~/.sov-cli.toml + ~/.sov-data.toml
Qdrant         ──►  data-cli embed/memory
:3002          ──►  data-cli dashboard
:3100          ──►  sov-cli MCP HTTP
```

## Build

```bash
git clone https://github.com/RICHPROPJC/sov-cli.git
cd sov-cli

# agent CLI
cargo build --release

# data CLI (nested crate — own Cargo.toml)
( cd sov-data-cli && cargo build --release )
```

Optional dashboard UI:

```bash
cd sov-data-cli/ui && npm install && npm run build
```

## Config examples

- `examples/sov-cli.toml.example` → `~/.sov-cli.toml`
- `examples/sov-data.toml.example` → `~/.sov-data.toml`

Env knobs commonly used by the data plane: `SOV_QDRANT_URL`, `SOV_SEARCH_URL`, `SOV_SUMMARIZE_URL`, `SOV_DATA_CLI_PATH`, …

## What was excluded for public release

- `target/`, release binaries, `data/`, embedding caches, onnxruntime tarballs
- Password-based SSH wrappers (including any `/usr/local/bin/sov`-style helper)
- Deploy/sync scripts and docker binds that mounted a personal `$HOME` or private LAN/Tailscale hosts
- Hardcoded machine paths in the MCP wrappers (public copies use `PATH` / env only)

## License

See `LICENSE` / `LICENSE-MIT` / `LICENSE-APACHE` for the root crate. Nested `sov-data-cli` follows the same personal-snapshot terms unless a file there says otherwise.
