# sov-cli

Personal snapshot of a Rust CLI (`sov-cli` **2.1.0**) used in Chau's local AI tooling stack.

This is **not** a polished product release. Some model / vision / compute routes are stale relative to the seats that are running today. Treat it as source you can build and wire to your own localhost services.

> The earlier public stub on this repo (0.1.0 MVP with mock `example.com` search/github) is superseded by this 2.1.0 tree. History is kept; no force-push.

## What it is

A namespaced JSON-friendly CLI with subcommands such as:

`search`, `read`, `compute`, `vision`, `act`, `github`, `hf`, `snapshot`, `config`, `completion`, `tools`, `version`, `doctor`, `config-validate`, `agent`, `sessions`, `mcp`, `skills`, `harness`

Exact surface evolves with the tree under `src/`.

## Build

Requirements: a recent Rust toolchain (`rust-toolchain.toml` pins the channel).

```bash
git clone https://github.com/RICHPROPJC/sov-cli.git
cd sov-cli
cargo build --release
cargo install --path . --force
```

Binary name: `sov-cli` (some local setups also alias `sov`).

## Config

Defaults are **localhost ports**, overridable in `~/.sov-cli.toml` or via env where noted.

Example `~/.sov-cli.toml`:

```toml
search_url = "http://127.0.0.1:8889"
vision_see_port = 8086
vision_ocr_port = 8086
vision_agent_port = 8088
compute_port = 8087
request_timeout = 30

[targets]
local = "127.0.0.1"
```

Optional env:

- `SOV_CLI_PATH` — used by `sov_mcp_server.py`
- `SOVA_API_HOST` — default `127.0.0.1`
- `SOV_MEMBUS_URL` — default `http://127.0.0.1:8100` (memory tool)

Copy `examples/sov-cli.toml.example` if present.

## Doctor (honest status)

`sov-cli doctor` probes the endpoints in your config. On 2026-12-05 a live check against Chau's box showed SearXNG up while compute `:8000` and vision `:8015` / `:8088` were down or mismatched with current seats. **Your** results depend on what you run locally.

## MCP wrapper

`sov_mcp_server.py` exposes a FastMCP server around the `sov-cli` binary on `PATH` (or `SOV_CLI_PATH`). It does not hardcode machine paths.

```bash
pip install mcp
python sov_mcp_server.py
```

## What was removed for public release

- Machine-specific deploy/build scripts that used password-based SSH and private hosts
- Internal `patches/` WIP tied to a single LAN/Tailscale layout
- Build caches (`target/`), release binaries, and personal data dirs

## License

See `LICENSE` / `LICENSE-MIT` / `LICENSE-APACHE` in-tree.
