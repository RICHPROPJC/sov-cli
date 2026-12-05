
using namespace System.Management.Automation
using namespace System.Management.Automation.Language

Register-ArgumentCompleter -Native -CommandName 'sov-cli' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)

    $commandElements = $commandAst.CommandElements
    $command = @(
        'sov-cli'
        for ($i = 1; $i -lt $commandElements.Count; $i++) {
            $element = $commandElements[$i]
            if ($element -isnot [StringConstantExpressionAst] -or
                $element.StringConstantType -ne [StringConstantType]::BareWord -or
                $element.Value.StartsWith('-') -or
                $element.Value -eq $wordToComplete) {
                break
        }
        $element.Value
    }) -join ';'

    $completions = @(switch ($command) {
        'sov-cli' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('-V', '-V ', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('--version', '--version', [CompletionResultType]::ParameterName, 'Print version')
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Search the web via local SearXNG')
            [CompletionResult]::new('read', 'read', [CompletionResultType]::ParameterValue, 'Read URL or local file (auto-detect)')
            [CompletionResult]::new('compute', 'compute', [CompletionResultType]::ParameterValue, 'Run LLM inference (local model proxy)')
            [CompletionResult]::new('vision', 'vision', [CompletionResultType]::ParameterValue, 'Analyze image with vision model (modes: see/ocr/agent)')
            [CompletionResult]::new('act', 'act', [CompletionResultType]::ParameterValue, 'Execute shell command')
            [CompletionResult]::new('github', 'github', [CompletionResultType]::ParameterValue, 'Clone and map a GitHub repository')
            [CompletionResult]::new('hf', 'hf', [CompletionResultType]::ParameterValue, 'Download or list HuggingFace model/dataset files')
            [CompletionResult]::new('snapshot', 'snapshot', [CompletionResultType]::ParameterValue, 'Capture screenshot with optional vision analysis')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'View or modify configuration')
            [CompletionResult]::new('completion', 'completion', [CompletionResultType]::ParameterValue, 'Generate shell completion script')
            [CompletionResult]::new('tools', 'tools', [CompletionResultType]::ParameterValue, 'List all available runtime tools')
            [CompletionResult]::new('version', 'version', [CompletionResultType]::ParameterValue, 'Show version and build information')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Check health of configured service endpoints')
            [CompletionResult]::new('config-validate', 'config-validate', [CompletionResultType]::ParameterValue, 'Validate configuration values')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'sov-cli;search' {
            [CompletionResult]::new('--depth', '--depth', [CompletionResultType]::ParameterName, 'Search depth: shallow|balanced|deep')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;read' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;compute' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;vision' {
            [CompletionResult]::new('--prompt', '--prompt', [CompletionResultType]::ParameterName, 'Instruction prompt')
            [CompletionResult]::new('--mode', '--mode', [CompletionResultType]::ParameterName, 'Vision mode: see (general), ocr (text extraction), agent (GUI ops)')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;act' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;github' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;hf' {
            [CompletionResult]::new('--include', '--include', [CompletionResultType]::ParameterName, 'File pattern to include (e.g. "*.safetensors")')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;snapshot' {
            [CompletionResult]::new('--vision-mode', '--vision-mode', [CompletionResultType]::ParameterName, 'Vision mode: see (general), ocr (text extraction), agent (GUI ops)')
            [CompletionResult]::new('--vision-prompt', '--vision-prompt', [CompletionResultType]::ParameterName, 'Optional prompt for vision analysis')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;config' {
            [CompletionResult]::new('--key', '--key', [CompletionResultType]::ParameterName, 'Configuration key to set (e.g., search_url, compute_port)')
            [CompletionResult]::new('--value', '--value', [CompletionResultType]::ParameterName, 'Value to set for the configuration key')
            [CompletionResult]::new('--delete', '--delete', [CompletionResultType]::ParameterName, 'Delete a configuration key by name')
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;completion' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;tools' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;version' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;doctor' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Show detailed diagnostic information')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;config-validate' {
            [CompletionResult]::new('--port', '--port', [CompletionResultType]::ParameterName, 'Model port for compute/vision')
            [CompletionResult]::new('--timeout', '--timeout', [CompletionResultType]::ParameterName, 'Request timeout in seconds')
            [CompletionResult]::new('--config', '--config', [CompletionResultType]::ParameterName, 'Path to config file (default: ~/.sov-cli.toml)')
            [CompletionResult]::new('--output', '--output', [CompletionResultType]::ParameterName, 'Output format: json (default) or plain')
            [CompletionResult]::new('--json', '--json', [CompletionResultType]::ParameterName, 'Output as formatted JSON')
            [CompletionResult]::new('--verbose', '--verbose', [CompletionResultType]::ParameterName, 'Verbose debug output')
            [CompletionResult]::new('-q', '-q', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('--quiet', '--quiet', [CompletionResultType]::ParameterName, 'Suppress non-essential output')
            [CompletionResult]::new('-h', '-h', [CompletionResultType]::ParameterName, 'Print help')
            [CompletionResult]::new('--help', '--help', [CompletionResultType]::ParameterName, 'Print help')
            break
        }
        'sov-cli;help' {
            [CompletionResult]::new('search', 'search', [CompletionResultType]::ParameterValue, 'Search the web via local SearXNG')
            [CompletionResult]::new('read', 'read', [CompletionResultType]::ParameterValue, 'Read URL or local file (auto-detect)')
            [CompletionResult]::new('compute', 'compute', [CompletionResultType]::ParameterValue, 'Run LLM inference (local model proxy)')
            [CompletionResult]::new('vision', 'vision', [CompletionResultType]::ParameterValue, 'Analyze image with vision model (modes: see/ocr/agent)')
            [CompletionResult]::new('act', 'act', [CompletionResultType]::ParameterValue, 'Execute shell command')
            [CompletionResult]::new('github', 'github', [CompletionResultType]::ParameterValue, 'Clone and map a GitHub repository')
            [CompletionResult]::new('hf', 'hf', [CompletionResultType]::ParameterValue, 'Download or list HuggingFace model/dataset files')
            [CompletionResult]::new('snapshot', 'snapshot', [CompletionResultType]::ParameterValue, 'Capture screenshot with optional vision analysis')
            [CompletionResult]::new('config', 'config', [CompletionResultType]::ParameterValue, 'View or modify configuration')
            [CompletionResult]::new('completion', 'completion', [CompletionResultType]::ParameterValue, 'Generate shell completion script')
            [CompletionResult]::new('tools', 'tools', [CompletionResultType]::ParameterValue, 'List all available runtime tools')
            [CompletionResult]::new('version', 'version', [CompletionResultType]::ParameterValue, 'Show version and build information')
            [CompletionResult]::new('doctor', 'doctor', [CompletionResultType]::ParameterValue, 'Check health of configured service endpoints')
            [CompletionResult]::new('config-validate', 'config-validate', [CompletionResultType]::ParameterValue, 'Validate configuration values')
            [CompletionResult]::new('help', 'help', [CompletionResultType]::ParameterValue, 'Print this message or the help of the given subcommand(s)')
            break
        }
        'sov-cli;help;search' {
            break
        }
        'sov-cli;help;read' {
            break
        }
        'sov-cli;help;compute' {
            break
        }
        'sov-cli;help;vision' {
            break
        }
        'sov-cli;help;act' {
            break
        }
        'sov-cli;help;github' {
            break
        }
        'sov-cli;help;hf' {
            break
        }
        'sov-cli;help;snapshot' {
            break
        }
        'sov-cli;help;config' {
            break
        }
        'sov-cli;help;completion' {
            break
        }
        'sov-cli;help;tools' {
            break
        }
        'sov-cli;help;version' {
            break
        }
        'sov-cli;help;doctor' {
            break
        }
        'sov-cli;help;config-validate' {
            break
        }
        'sov-cli;help;help' {
            break
        }
    })

    $completions.Where{ $_.CompletionText -like "$wordToComplete*" } |
        Sort-Object -Property ListItemText
}
{"status":"completion_generated"}
