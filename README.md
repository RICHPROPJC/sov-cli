# sov-cli

`sov-cli` 是給 Sovereign 資料流程用的 namespaced 命令列工具。輸出固定包成 JSON：

```json
{ "success": true, "data": { ... } }
```

失敗時為 `{ "success": false, "error": "..." }`，並以結束碼 `1` 退出。

## 建置

需要 Rust ≥ 1.83（edition 2021）。依賴版本已釘選，避免抓到需要更新 toolchain 的 crate。

```bash
git clone https://github.com/RICHPROPJC/sov-cli.git
cd sov-cli
cargo build --release
```

二進位在 `target/release/sov-cli`。

## 用法

```bash
sov-cli <namespace> <action> [flags]
sov-cli --help
```

全域旗標：

| 旗標 | 說明 |
|------|------|
| `--json` | 已保留；目前無論有無此旗標，成功／失敗輸出都是 JSON |
| `--dry-run` | 已保留；目前 dispatch 尚未讀取此旗標 |

### 指令一覽

| 指令 | 參數 | 現況 |
|------|------|------|
| `web search` | `--query <string>` | 回傳 stub 搜尋結果（含 `original_query`） |
| `web extract` | `--url <string>` | 回傳 stub markdown |
| `github fetch` | `--url <string>` | 回傳 stub 目錄樹（不實際 clone） |
| `browser snapshot` | `--url` 可選 | stub：`other_namespace_placeholder` |
| `browser act` | `--action`，可選 `--x` / `--y` | stub |
| `local search` | `--keyword <string>` | stub |
| `local read` | `--path <string>` | stub |
| `sys act` | `--action <string>` | stub |
| `sys status` | 無 | stub |

### 範例

```bash
cargo run -- web search --query "sovereign cli"
cargo run -- web extract --url "https://example.com"
cargo run -- github fetch --url "https://github.com/RICHPROPJC/sov-cli"
cargo run -- local search --keyword "CliResponse"
cargo run -- sys status
```

Agent 用的指令卡在 [`reference/`](reference/)：描述參數形狀與何時該用哪個 namespace，並標明目前為 stub 的部分。

## 專案結構

```
src/main.rs          # 解析參數、dispatch、包 JSON
src/cmd/mod.rs       # clap 命令樹與 dispatch
src/tools/mod.rs     # web.search / github.fetch 實作（目前為 stub）
src/schemas/mod.rs   # CliResponse 成功／錯誤 envelope
reference/*.md       # 各指令的參數與回傳說明
```

## 說明

這個 repo 目前是可用的 CLI 骨架：命令樹、JSON envelope、以及 `web search` / `web extract` / `github fetch` 的 stub 回傳都已接上。尚未接上真實搜尋、瀏覽器或本機索引；不要把 `reference/` 舊文案裡的能力宣稱當成已實作功能。
