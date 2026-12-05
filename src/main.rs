//! sov-cli — Universal Agent Adapter CLI
//!
//! This is the main entry point for sov-cli, a command-line tool that provides
//! unified access to various AI/ML services including compute, vision, search,
//! and system automation tools.

pub mod cmd;
pub mod config;
pub mod error;
pub mod runtime;
pub mod schemas;
pub mod tools;
use clap::Parser;
use cmd::Opts;
use schemas::CliResponse;

#[tokio::main]
async fn main() {
    let opts = Opts::parse();

    // Store quiet flag for use in error paths
    let quiet = opts.quiet;

    // Use custom config path if provided via --config flag
    let config = if let Some(ref custom_path) = opts.config {
        config::SovaConfig::load_from_path(std::path::PathBuf::from(custom_path))
    } else {
        config::SovaConfig::load()
    };

    let output_format = opts.output.clone();
    let json_output = opts.json;

    // Verbose output
    if opts.verbose {
        let config_display = if let Some(ref custom_path) = opts.config {
            custom_path.clone()
        } else {
            config::SovaConfig::config_path().display().to_string()
        };
        eprintln!("Config file: {}", config_display);
        eprintln!("Compute port: {}", config.get_compute_port());
        eprintln!("Search URL: {}", config.get_search_url());
        eprintln!("Request timeout: {} seconds", config.get_request_timeout());
    }

    let config_path = opts.config.clone();
    let result = cmd::dispatch(opts, &config, config_path).await;

    // Determine output mode:
    // - --json flag uses CliResponse wrapper (backward compatibility)
    // - --output plain prints human-readable output
    // - otherwise print raw JSON value (default)
    let use_cli_response = json_output;
    let use_plain = output_format == "plain";

    if use_cli_response {
        match result {
            Ok(data) => {
                let resp = CliResponse::<serde_json::Value>::success(data);
                println!(
                    "{}",
                    serde_json::to_string_pretty(&resp)
                        .expect("Failed to serialize response to JSON")
                );
            }
            Err(e) => {
                let error_msg = format!("{:#}", e);
                let resp = CliResponse::<()>::error(error_msg);
                println!(
                    "{}",
                    serde_json::to_string_pretty(&resp)
                        .expect("Failed to serialize response to JSON")
                );
                std::process::exit(1);
            }
        }
    } else {
        match result {
            Ok(data) => {
                // For plain output, try to extract and print just the data content
                if use_plain {
                    if let Some(obj) = data.as_object() {
                        if let Some(data_field) = obj.get("data") {
                            println!("{}", data_field);
                        } else {
                            println!("{}", data);
                        }
                    } else {
                        println!("{}", data);
                    }
                } else {
                    // Default behavior: print raw JSON value
                    println!("{}", data);
                }
            }
            Err(e) => {
                // For plain output, print just "Error: {message}" to stderr
                if use_plain {
                    eprintln!("Error: {:#}", e);
                } else {
                    eprintln!("Error: {:#}", e);
                    if !quiet {
                        eprintln!("Run with --help for usage information");
                    }
                }
                std::process::exit(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to parse args from a slice
    fn parse_args(args: &[&str]) -> Result<cmd::Opts, clap::error::Error> {
        cmd::Opts::try_parse_from(args)
    }

    #[test]
    fn test_cli_defaults_are_correct() {
        // Test that default values for Opts are correct
        let opts = parse_args(&["sov-cli", "version"]).expect("should parse valid args");

        assert!(!opts.json, "json flag should default to false");
        assert!(!opts.verbose, "verbose flag should default to false");
        assert!(!opts.quiet, "quiet flag should default to false");
        assert_eq!(opts.output, "json", "output should default to \"json\"");
        assert_eq!(opts.timeout, 30, "timeout should default to 30 seconds");
        assert!(opts.port.is_none(), "port should default to None");
        assert!(opts.config.is_none(), "config should default to None");
    }

    #[test]
    fn test_json_flag_parses_correctly() {
        // Test --json flag sets json to true
        let opts = parse_args(&["sov-cli", "--json", "version"]).expect("should parse --json");

        assert!(opts.json, "json flag should be true when --json is set");
    }

    #[test]
    fn test_json_flag_long_form() {
        // Test --json long form
        let opts = parse_args(&["sov-cli", "--json", "compute", "test"]).expect("should parse --json");

        assert!(opts.json, "--json should set json to true");
    }

    #[test]
    fn test_json_flag_false_by_default() {
        // Test that without --json flag, json is false
        let opts = parse_args(&["sov-cli", "version"]).expect("should parse without --json");

        assert!(!opts.json, "json should be false by default");
    }

    #[test]
    fn test_quiet_flag_parses_correctly() {
        // Test --quiet flag
        let opts = parse_args(&["sov-cli", "--quiet", "version"]).expect("should parse --quiet");

        assert!(opts.quiet, "quiet flag should be true when --quiet is set");
    }

    #[test]
    fn test_quiet_flag_short_form() {
        // Test -q short form
        let opts = parse_args(&["sov-cli", "-q", "version"]).expect("should parse -q");

        assert!(opts.quiet, "quiet flag should be true when -q is set");
    }

    #[test]
    fn test_quiet_flag_false_by_default() {
        // Test that without --quiet flag, quiet is false
        let opts = parse_args(&["sov-cli", "version"]).expect("should parse without --quiet");

        assert!(!opts.quiet, "quiet should be false by default");
    }

    #[test]
    fn test_verbose_flag_parses_correctly() {
        // Test --verbose flag
        let opts = parse_args(&["sov-cli", "--verbose", "version"]).expect("should parse --verbose");

        assert!(opts.verbose, "verbose flag should be true when --verbose is set");
    }

    #[test]
    fn test_verbose_flag_false_by_default() {
        // Test that without --verbose flag, verbose is false
        let opts = parse_args(&["sov-cli", "version"]).expect("should parse without --verbose");

        assert!(!opts.verbose, "verbose should be false by default");
    }

    #[test]
    fn test_invalid_subcommand_produces_error() {
        // Test that an invalid subcommand produces an error
        let result = parse_args(&["sov-cli", "invalid_subcommand"]);

        assert!(result.is_err(), "invalid subcommand should produce error");

        let err_msg = match result {
            Ok(_) => panic!("expected error but got success"),
            Err(e) => e.to_string(),
        };

        // Verify the error message contains useful information
        assert!(
            err_msg.contains("invalid_subcommand") || err_msg.contains("unrecognized") || err_msg.contains("unknown"),
            "error message should mention the invalid command, got: {}",
            err_msg
        );
    }

    #[test]
    fn test_missing_subcommand_produces_error() {
        // Test that missing subcommand produces an error
        let result = parse_args(&["sov-cli"]);

        assert!(result.is_err(), "missing subcommand should produce error");

        let err_msg = match result {
            Ok(_) => panic!("expected error but got success"),
            Err(e) => e.to_string(),
        };

        // Verify error message mentions required subcommand
        assert!(
            err_msg.contains("required") || err_msg.contains("command") || err_msg.contains("subcommand"),
            "error message should mention required command, got: {}",
            err_msg
        );
    }

    #[test]
    fn test_port_flag_parses_correctly() {
        // Test --port flag
        let opts = parse_args(&["sov-cli", "--port", "8080", "compute", "test"]).expect("should parse --port");

        assert_eq!(opts.port, Some(8080), "port should be 8080 when --port 8080 is set");
    }

    #[test]
    fn test_timeout_flag_parses_correctly() {
        // Test --timeout flag overrides default
        let opts = parse_args(&["sov-cli", "--timeout", "60", "compute", "test"]).expect("should parse --timeout");

        assert_eq!(opts.timeout, 60, "timeout should be 60 when --timeout 60 is set");
    }

    #[test]
    fn test_config_flag_parses_correctly() {
        // Test --config flag
        let opts = parse_args(&["sov-cli", "--config", "/path/to/config.toml", "version"])
            .expect("should parse --config");

        assert_eq!(
            opts.config,
            Some("/path/to/config.toml".to_string()),
            "config should be set to provided path"
        );
    }

    #[test]
    fn test_output_flag_json() {
        // Test --output json
        let opts = parse_args(&["sov-cli", "--output", "json", "version"]).expect("should parse --output json");

        assert_eq!(opts.output, "json", "output should be 'json'");
    }

    #[test]
    fn test_output_flag_plain() {
        // Test --output plain
        let opts = parse_args(&["sov-cli", "--output", "plain", "version"]).expect("should parse --output plain");

        assert_eq!(opts.output, "plain", "output should be 'plain'");
    }

    #[test]
    fn test_multiple_global_flags_combination() {
        // Test combination of multiple global flags
        let opts = parse_args(&[
            "sov-cli",
            "--json",
            "--verbose",
            "--quiet",
            "--port",
            "9000",
            "--timeout",
            "90",
            "version",
        ])
        .expect("should parse multiple global flags");

        assert!(opts.json, "json should be true");
        assert!(opts.verbose, "verbose should be true");
        assert!(opts.quiet, "quiet should be true");
        assert_eq!(opts.port, Some(9000), "port should be 9000");
        assert_eq!(opts.timeout, 90, "timeout should be 90");
    }
}
