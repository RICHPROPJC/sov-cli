# name: github.fetch
# purpose: 依 GitHub URL 取得倉庫路徑與高層檔案樹（唯讀）
# when_to_use: Agent 需要某個公開／可存取倉庫的結構地圖時。
# required_inputs: {"url": "string"}
# returns: {"folder_path": "...", "tree": {...}}
# example: `sov-cli github fetch --url "https://github.com/RICHPROPJC/sov-cli"`
# status: 目前回傳 stub 目錄樹，不會真正 clone。
# do_not_use_when: 不要用來改寫或推送遠端程式碼；此指令設計為唯讀抓取。
