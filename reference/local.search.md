# name: local.search
# purpose: 極速搜尋本機電腦的檔案路徑與內容，自動避開 node_modules 與 .git
# when_to_use: 當 Agent 在本機迷失空間方位，或者需要快速定位某個專案的源碼在哪裡時。
# required_inputs: {"keyword": "string"}
# returns: {"results": [{"file_path": "/path...", "line_snippet": "..."}]}
# example: `sov-cli local search --keyword "CliResponse" --json`
# do_not_use_when: 不可用來搜索網際網路或外部新聞，這只針對本地硬碟（Local Disk）。
