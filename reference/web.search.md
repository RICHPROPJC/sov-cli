# name: web.search
# purpose: 搜尋即時網頁資料或外部事實
# when_to_use: 當 Agent 缺乏內部知識，需要查證最新資訊或找尋特定網址時。
# required_inputs: {"query": "string"}
# returns: {"results": [{"title": "...", "url": "...", "snippet": "..."}]}
# example: `sov-cli web search --query "MiniMax NVFP4 vs Qwen3.5" --json`
# do_not_use_when: 本地檔案搜尋時（請用 local.search）。
