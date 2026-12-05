# sov-data-cli (nested in sov-cli team)

This crate lives under the **[sov-cli](https://github.com/RICHPROPJC/sov-cli)** monorepo. Start at the [root README](../README.md) and [docs/TEAM_RUNTIME.md](../docs/TEAM_RUNTIME.md) for how it runs next to `sov-cli`.

Personal snapshot of a Rust **data** CLI (`sov-data-cli` **0.1.0**): video / document / web crawl / spider / search-harvest / memory / MCP / dashboard UI source.

## Build

```bash
cd sov-data-cli
cargo build --release
cargo install --path . --force
```

## Commands (high level)

`video`, `document`, `web`, `batch-web`, `search-harvest`, `spider`, `summarize-web`, `agent`, `memory`, `serve`, `mcp` — see `src/` / `--help`.

## Config / env

- `SOV_SEARCH_URL` — default `http://127.0.0.1:8889`
- `SOV_QDRANT_URL` — default `http://127.0.0.1:6334`
- `SOV_WHISPER_MODEL` — Whisper ggml path (default `models/ggml-base.bin`)
- `SOV_SUMMARIZE_URL` / `SOV_SUMMARIZE_MODEL`, `SOV_REVIEW_URL` / `SOV_REVIEW_MODEL`, `SOV_MARS_URL`
- `QWEN_RERANK_URL` / `QWEN_RERANK_MODEL`
- `SOV_DATA_CLI_PATH` — for `sov_data_mcp_server.py`

```bash
cd ui && npm install && npm run build
```

`serve --port 3002` is the historical dashboard port; bind whatever you need.

## MCP

```bash
pip install mcp
python sov_data_mcp_server.py
```

## Excluded

`data/`, caches, onnxruntime blobs, `ui/node_modules`, credentialed deploy/SSH wrappers, binaries, `target/`.
