# name: local.search
# purpose: 搜尋本機檔案路徑或內容
# when_to_use: 需要在本機專案裡定位關鍵字或檔案時。
# required_inputs: {"keyword": "string"}
# returns: {"results": [{"file_path": "...", "line_snippet": "..."}]}（目標形狀）
# example: `sov-cli local search --keyword "CliResponse"`
# status: 命令已註冊，dispatch 目前回傳 stub（`other_namespace_placeholder`），尚未做真實本機索引。
# do_not_use_when: 網際網路搜尋請用 `web search`。
