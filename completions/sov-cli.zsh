#compdef sov-cli

autoload -U is-at-least

_sov-cli() {
    typeset -A opt_args
    typeset -a _arguments_options
    local ret=1

    if is-at-least 5.2; then
        _arguments_options=(-s -S -C)
    else
        _arguments_options=(-s -C)
    fi

    local context curcontext="$curcontext" state line
    _arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
'-V[Print version]' \
'--version[Print version]' \
":: :_sov-cli_commands" \
"*::: :->sov-cli" \
&& ret=0
    case $state in
    (sov-cli)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:sov-cli-command-$line[1]:"
        case $line[1] in
            (search)
_arguments "${_arguments_options[@]}" : \
'--depth=[Search depth\: shallow|balanced|deep]:DEPTH:_default' \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':query -- Search query:_default' \
&& ret=0
;;
(read)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':path -- URL or file path:_default' \
&& ret=0
;;
(compute)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':prompt -- Prompt to send to model:_default' \
&& ret=0
;;
(vision)
_arguments "${_arguments_options[@]}" : \
'--prompt=[Instruction prompt]:PROMPT:_default' \
'--mode=[Vision mode\: see (general), ocr (text extraction), agent (GUI ops)]:MODE:_default' \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':image -- Image file path or URL:_default' \
&& ret=0
;;
(act)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':command -- Command to execute (passed to sh -c):_default' \
&& ret=0
;;
(github)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':repo -- Repository URL or owner/repo:_default' \
&& ret=0
;;
(hf)
_arguments "${_arguments_options[@]}" : \
'--include=[File pattern to include (e.g. "*.safetensors")]:INCLUDE:_default' \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':repo -- Repository (e.g. "meta-llama/Llama-3.1-8B"):_default' \
&& ret=0
;;
(snapshot)
_arguments "${_arguments_options[@]}" : \
'--vision-mode=[Vision mode\: see (general), ocr (text extraction), agent (GUI ops)]:VISION_MODE:_default' \
'--vision-prompt=[Optional prompt for vision analysis]:VISION_PROMPT:_default' \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
&& ret=0
;;
(config)
_arguments "${_arguments_options[@]}" : \
'--key=[Configuration key to set (e.g., search_url, compute_port)]:KEY:_default' \
'--value=[Value to set for the configuration key]:VALUE:_default' \
'--delete=[Delete a configuration key by name]:DELETE:_default' \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
&& ret=0
;;
(completion)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
':shell -- Shell type\: bash, zsh, fish, elvish, powershell:_default' \
&& ret=0
;;
(tools)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
&& ret=0
;;
(version)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
&& ret=0
;;
(doctor)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--verbose[Show detailed diagnostic information]' \
'--json[Output as formatted JSON]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
&& ret=0
;;
(config-validate)
_arguments "${_arguments_options[@]}" : \
'--port=[Model port for compute/vision]:PORT:_default' \
'--timeout=[Request timeout in seconds]:TIMEOUT:_default' \
'--config=[Path to config file (default\: ~/.sov-cli.toml)]:CONFIG:_default' \
'--output=[Output format\: json (default) or plain]:OUTPUT:_default' \
'--json[Output as formatted JSON]' \
'--verbose[Verbose debug output]' \
'-q[Suppress non-essential output]' \
'--quiet[Suppress non-essential output]' \
'-h[Print help]' \
'--help[Print help]' \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
":: :_sov-cli__subcmd__help_commands" \
"*::: :->help" \
&& ret=0

    case $state in
    (help)
        words=($line[1] "${words[@]}")
        (( CURRENT += 1 ))
        curcontext="${curcontext%:*:*}:sov-cli-help-command-$line[1]:"
        case $line[1] in
            (search)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(read)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(compute)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(vision)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(act)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(github)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(hf)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(snapshot)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(config)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(completion)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(tools)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(version)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(doctor)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(config-validate)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
(help)
_arguments "${_arguments_options[@]}" : \
&& ret=0
;;
        esac
    ;;
esac
;;
        esac
    ;;
esac
}

(( $+functions[_sov-cli_commands] )) ||
_sov-cli_commands() {
    local commands; commands=(
'search:Search the web via local SearXNG' \
'read:Read URL or local file (auto-detect)' \
'compute:Run LLM inference (local model proxy)' \
'vision:Analyze image with vision model (modes\: see/ocr/agent)' \
'act:Execute shell command' \
'github:Clone and map a GitHub repository' \
'hf:Download or list HuggingFace model/dataset files' \
'snapshot:Capture screenshot with optional vision analysis' \
'config:View or modify configuration' \
'completion:Generate shell completion script' \
'tools:List all available runtime tools' \
'version:Show version and build information' \
'doctor:Check health of configured service endpoints' \
'config-validate:Validate configuration values' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'sov-cli commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__act_commands] )) ||
_sov-cli__subcmd__act_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli act commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__completion_commands] )) ||
_sov-cli__subcmd__completion_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli completion commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__compute_commands] )) ||
_sov-cli__subcmd__compute_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli compute commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__config_commands] )) ||
_sov-cli__subcmd__config_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli config commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__config-validate_commands] )) ||
_sov-cli__subcmd__config-validate_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli config-validate commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__doctor_commands] )) ||
_sov-cli__subcmd__doctor_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli doctor commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__github_commands] )) ||
_sov-cli__subcmd__github_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli github commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help_commands] )) ||
_sov-cli__subcmd__help_commands() {
    local commands; commands=(
'search:Search the web via local SearXNG' \
'read:Read URL or local file (auto-detect)' \
'compute:Run LLM inference (local model proxy)' \
'vision:Analyze image with vision model (modes\: see/ocr/agent)' \
'act:Execute shell command' \
'github:Clone and map a GitHub repository' \
'hf:Download or list HuggingFace model/dataset files' \
'snapshot:Capture screenshot with optional vision analysis' \
'config:View or modify configuration' \
'completion:Generate shell completion script' \
'tools:List all available runtime tools' \
'version:Show version and build information' \
'doctor:Check health of configured service endpoints' \
'config-validate:Validate configuration values' \
'help:Print this message or the help of the given subcommand(s)' \
    )
    _describe -t commands 'sov-cli help commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__act_commands] )) ||
_sov-cli__subcmd__help__subcmd__act_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help act commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__completion_commands] )) ||
_sov-cli__subcmd__help__subcmd__completion_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help completion commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__compute_commands] )) ||
_sov-cli__subcmd__help__subcmd__compute_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help compute commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__config_commands] )) ||
_sov-cli__subcmd__help__subcmd__config_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help config commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__config-validate_commands] )) ||
_sov-cli__subcmd__help__subcmd__config-validate_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help config-validate commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__doctor_commands] )) ||
_sov-cli__subcmd__help__subcmd__doctor_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help doctor commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__github_commands] )) ||
_sov-cli__subcmd__help__subcmd__github_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help github commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__help_commands] )) ||
_sov-cli__subcmd__help__subcmd__help_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help help commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__hf_commands] )) ||
_sov-cli__subcmd__help__subcmd__hf_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help hf commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__read_commands] )) ||
_sov-cli__subcmd__help__subcmd__read_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help read commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__search_commands] )) ||
_sov-cli__subcmd__help__subcmd__search_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help search commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__snapshot_commands] )) ||
_sov-cli__subcmd__help__subcmd__snapshot_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help snapshot commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__tools_commands] )) ||
_sov-cli__subcmd__help__subcmd__tools_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help tools commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__version_commands] )) ||
_sov-cli__subcmd__help__subcmd__version_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help version commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__help__subcmd__vision_commands] )) ||
_sov-cli__subcmd__help__subcmd__vision_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli help vision commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__hf_commands] )) ||
_sov-cli__subcmd__hf_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli hf commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__read_commands] )) ||
_sov-cli__subcmd__read_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli read commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__search_commands] )) ||
_sov-cli__subcmd__search_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli search commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__snapshot_commands] )) ||
_sov-cli__subcmd__snapshot_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli snapshot commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__tools_commands] )) ||
_sov-cli__subcmd__tools_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli tools commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__version_commands] )) ||
_sov-cli__subcmd__version_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli version commands' commands "$@"
}
(( $+functions[_sov-cli__subcmd__vision_commands] )) ||
_sov-cli__subcmd__vision_commands() {
    local commands; commands=()
    _describe -t commands 'sov-cli vision commands' commands "$@"
}

if [ "$funcstack[1]" = "_sov-cli" ]; then
    _sov-cli "$@"
else
    compdef _sov-cli sov-cli
fi
{"status":"completion_generated"}
