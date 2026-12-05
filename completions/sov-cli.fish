# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_sov_cli_global_optspecs
	string join \n port= timeout= config= json verbose q/quiet output= h/help V/version
end

function __fish_sov_cli_needs_command
	# Figure out if the current invocation already has a command.
	set -l cmd (commandline -opc)
	set -e cmd[1]
	argparse -s (__fish_sov_cli_global_optspecs) -- $cmd 2>/dev/null
	or return
	if set -q argv[1]
		# Also print the command, so this can be used to figure out what it is.
		echo $argv[1]
		return 1
	end
	return 0
end

function __fish_sov_cli_using_subcommand
	set -l cmd (__fish_sov_cli_needs_command)
	test -z "$cmd"
	and return 1
	contains -- $cmd[1] $argv
end

complete -c sov-cli -n "__fish_sov_cli_needs_command" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_needs_command" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_needs_command" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_needs_command" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_needs_command" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -s V -l version -d 'Print version'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "search" -d 'Search the web via local SearXNG'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "read" -d 'Read URL or local file (auto-detect)'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "compute" -d 'Run LLM inference (local model proxy)'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "vision" -d 'Analyze image with vision model (modes: see/ocr/agent)'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "act" -d 'Execute shell command'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "github" -d 'Clone and map a GitHub repository'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "hf" -d 'Download or list HuggingFace model/dataset files'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "snapshot" -d 'Capture screenshot with optional vision analysis'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "config" -d 'View or modify configuration'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "completion" -d 'Generate shell completion script'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "tools" -d 'List all available runtime tools'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "version" -d 'Show version and build information'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "doctor" -d 'Check health of configured service endpoints'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "config-validate" -d 'Validate configuration values'
complete -c sov-cli -n "__fish_sov_cli_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -l depth -d 'Search depth: shallow|balanced|deep' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand search" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand read" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand compute" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l prompt -d 'Instruction prompt' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l mode -d 'Vision mode: see (general), ocr (text extraction), agent (GUI ops)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand vision" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand act" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand github" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -l include -d 'File pattern to include (e.g. "*.safetensors")' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand hf" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l vision-mode -d 'Vision mode: see (general), ocr (text extraction), agent (GUI ops)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l vision-prompt -d 'Optional prompt for vision analysis' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand snapshot" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l key -d 'Configuration key to set (e.g., search_url, compute_port)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l value -d 'Value to set for the configuration key' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l delete -d 'Delete a configuration key by name' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand completion" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand tools" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand version" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -l verbose -d 'Show detailed diagnostic information'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand doctor" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -l port -d 'Model port for compute/vision' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -l timeout -d 'Request timeout in seconds' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -l config -d 'Path to config file (default: ~/.sov-cli.toml)' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -l output -d 'Output format: json (default) or plain' -r
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -l json -d 'Output as formatted JSON'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -l verbose -d 'Verbose debug output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -s q -l quiet -d 'Suppress non-essential output'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand config-validate" -s h -l help -d 'Print help'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "search" -d 'Search the web via local SearXNG'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "read" -d 'Read URL or local file (auto-detect)'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "compute" -d 'Run LLM inference (local model proxy)'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "vision" -d 'Analyze image with vision model (modes: see/ocr/agent)'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "act" -d 'Execute shell command'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "github" -d 'Clone and map a GitHub repository'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "hf" -d 'Download or list HuggingFace model/dataset files'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "snapshot" -d 'Capture screenshot with optional vision analysis'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "config" -d 'View or modify configuration'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "completion" -d 'Generate shell completion script'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "tools" -d 'List all available runtime tools'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "version" -d 'Show version and build information'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "doctor" -d 'Check health of configured service endpoints'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "config-validate" -d 'Validate configuration values'
complete -c sov-cli -n "__fish_sov_cli_using_subcommand help; and not __fish_seen_subcommand_from search read compute vision act github hf snapshot config completion tools version doctor config-validate help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
{"status":"completion_generated"}
