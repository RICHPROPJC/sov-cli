# name: github.fetch
# purpose: 一鍵下載 GitHub 倉庫並取得高層次的檔案結構地圖
# when_to_use: 當 Agent 被要求分析某個 GitHub 專案、尋找其中文件、或理解架構時。
# required_inputs: {"url": "string"}
# returns: {"folder_path": "/tmp/repo_x", "tree": {"src": ["..."], "README.md": null}}
# example: `sov-cli github fetch --url "https://github.com/bytedance/UI-TARS-desktop" --json`
# do_not_use_when: 不可用於直接修改或上傳 code。這只是「唯讀 (read-only)」抓取工具。
