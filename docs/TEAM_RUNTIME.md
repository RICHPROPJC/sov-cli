# sov-cli + sov-data-cli joint runtime

How the two binaries fit together in a typical local stack. Ports and env below match the **shape** verified on the author’s machine (2026-12-05), rewritten for **localhost** so the tree stays releasable.

## Roles

| Binary | Job |
|--------|-----|
| `sov-cli` | Agent adapter: SearXNG search, URL/file read, GitHub/HF helpers, vision/compute proxies, native `agent` loop, Rust `mcp` (stdio **or** HTTP), sessions/skills/harness |
| `sov-data-cli` | Data plane: video / document / crawl / spider / search-harvest, embedding → Qdrant, SQLite/FadeMem memory, REST + dashboard (`serve`), its own `mcp` |

They are **siblings**, not one crate calling the other at compile time. Agents usually talk to both through MCP wrappers or by shelling out to each CLI.

## Live-shaped topology (localhost defaults)

```
                    ┌─────────────────────────┐
  SearXNG / gateway │  http://127.0.0.1:8889  │  ← sov-cli search (+ data-cli harvest)
                    └─────────────────────────┘
  LLM / vision seats│  ports you configure    │  ← ~/.sov-cli.toml compute/vision_*
                    └─────────────────────────┘
  Qdrant            │  http://127.0.0.1:6333  │  HTTP API
                    │  http://127.0.0.1:6334  │  often used as gRPC/alt URL in env
                    └─────────────────────────┘
  sov-data-cli serve│  http://127.0.0.1:3002  │  REST + dashboard UI
  sov-cli mcp --http│  http://127.0.0.1:3100  │  Rust MCP over HTTP
```

Verified pattern on the author host (names only):

1. **`sov-data-serve`** — image built from `sov-data-cli`, entrypoint `sov-data-cli`, cmd `serve --port 3002`, host networking. Dashboard answered HTTP 200 on `:3002`.
2. **`sov-mcp`** — still based on the data-cli image family, but **runs the `sov-cli` binary**: `sov-cli mcp --http 3100`, with working directory set to the data-cli tree, `QDRANT_URL=http://127.0.0.1:6334`, and `SOVA_API_HOST` pointing at the API host the tools should use. `:3100` was listening (MCP root may 404 without a session — expected).
3. **`qdrant`** — official image, host networking, persistent storage volume; `:6333` healthy.

So: **data-cli owns ingest + dashboard; sov-cli owns the HTTP MCP façade that agents often attach to**, while both can also expose stdio MCP (`sov-cli mcp`, `sov-data-cli mcp`) or the Python FastMCP wrappers in-repo.

## Config files

### `~/.sov-cli.toml`

Used by `sov-cli` (search URL, vision/compute ports, named targets). Example with localhost only: `examples/sov-cli.toml.example`.

### `~/.sov-data.toml`

Used by `sov-data-cli` for summarize / review / Mars LLM URLs and search gateway. Example: `examples/sov-data.toml.example`. Prefer env overrides when possible (`SOV_QDRANT_URL`, `SOV_SEARCH_URL`, `SOV_SUMMARIZE_URL`, … — see `sov-data-cli/README.md`).

## MCP wrappers

| File | Wraps |
|------|--------|
| `sov_mcp_server.py` | `sov-cli` via `PATH` / `SOV_CLI_PATH` |
| `sov-data-cli/sov_data_mcp_server.py` | `sov-data-cli` via `PATH` / `SOV_DATA_CLI_PATH` |

Public copies do **not** SSH to a remote box and do **not** hardcode home directories.

## Suggested local bring-up

```bash
# 1) Qdrant
docker run -d --name qdrant --network host -v "$PWD/qdrant-storage:/qdrant/storage" qdrant/qdrant:latest

# 2) Build both binaries
cargo build --release
( cd sov-data-cli && cargo build --release )

# 3) Dashboard
./sov-data-cli/target/release/sov-data-cli serve --port 3002

# 4) HTTP MCP (sov-cli), optional env for memory/qdrant
export QDRANT_URL=http://127.0.0.1:6334
export SOVA_API_HOST=127.0.0.1
./target/release/sov-cli mcp --http 3100
```

Or use `docker-compose.team.yml` in this repo for a compose-shaped sketch of the same roles.

## Data flow (typical)

1. Agent asks **sov-cli** to `search` / `read` / `agent` (web + tools).
2. Heavy ingest (video, crawl, spider, harvest) goes through **sov-data-cli** → embeddings → **Qdrant** (+ SQLite memory ops).
3. Dashboard on **:3002** inspects data-plane state.
4. Long-running agent UIs often attach to **sov-cli MCP :3100** while still calling data-cli tools via the Python wrapper or shell.

## Honesty

This snapshot is slightly **stale** relative to whatever seats you run today. `sov-cli doctor` only checks what is in *your* config. Do not ship machine-specific paths, Tailscale IPs, or credentialed wrappers into forks of this tree.
