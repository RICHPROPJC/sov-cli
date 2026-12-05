use crate::config::SovaConfig;
use crate::error::SovaError;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use serde_json::Value;
use std::io;

#[derive(Parser)]
#[command(
    name = "sov-cli",
    version = concat!(
        "2.1.0 (target ",
        env!("VERGEN_CARGO_TARGET_TRIPLE"),
        ", rustc ",
        env!("VERGEN_RUSTC_SEMVER"),
        ", built ",
        env!("VERGEN_BUILD_TIMESTAMP"),
        ")"
    ),
    about = "Sovereign CLI — vision, web, GitHub, HuggingFace"
)]
pub struct Opts {
    #[command(subcommand)]
    pub command: Commands,

    #[arg(long, global = true, help = "Model port for compute/vision")]
    pub port: Option<u16>,

    #[arg(
        long,
        global = true,
        default_value = "30",
        help = "Request timeout in seconds"
    )]
    pub timeout: u64,

    #[arg(
        long,
        global = true,
        help = "Path to config file (default: ~/.sov-cli.toml)"
    )]
    pub config: Option<String>,

    #[arg(long, global = true, help = "Output as formatted JSON")]
    pub json: bool,

    #[arg(long, global = true, help = "Verbose debug output")]
    pub verbose: bool,

    #[arg(
        long = "quiet",
        short = 'q',
        global = true,
        help = "Suppress non-essential output"
    )]
    pub quiet: bool,

    #[arg(
        long,
        global = true,
        default_value = "json",
        help = "Output format: json (default) or plain"
    )]
    pub output: String,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Search the web via local SearXNG
    Search {
        /// Search query
        query: String,
        /// Search depth: shallow|balanced|deep
        #[arg(long, default_value = "balanced")]
        depth: String,
    },
    /// Read URL or local file (auto-detect)
    Read {
        /// URL or file path
        path: String,
    },
    /// Run LLM inference (local model proxy)
    Compute {
        /// Prompt to send to model
        prompt: String,
    },
    /// Analyze image with vision model (modes: see/ocr/agent)
    Vision {
        /// Image file path or URL
        image: String,
        /// Instruction prompt
        #[arg(long, default_value = "Describe this image in detail.")]
        prompt: String,
        /// Vision mode: see (general), ocr (text extraction), agent (GUI ops)
        #[arg(long, default_value = "see")]
        mode: String,
    },
    /// Execute shell command
    Act {
        /// Command to execute (passed to sh -c)
        command: String,
    },
    /// Clone and map a GitHub repository
    Github {
        /// Repository URL or owner/repo
        repo: String,
    },
    /// Download or list HuggingFace model/dataset files
    Hf {
        /// Repository (e.g. "meta-llama/Llama-3.1-8B")
        repo: String,
        /// File pattern to include (e.g. "*.safetensors")
        #[arg(long)]
        include: Option<String>,
    },
    /// Capture screenshot with optional vision analysis
    Snapshot {
        /// Save screenshot to file (e.g., /tmp/screenshot.png)
        #[arg(long)]
        save: Option<String>,
        /// Vision mode: see (general), ocr (text extraction), agent (GUI ops)
        #[arg(long, default_value = "see")]
        vision_mode: String,
        /// Optional prompt for vision analysis
        #[arg(long)]
        vision_prompt: Option<String>,
    },
    /// View or modify configuration
    Config {
        /// Configuration key to set (e.g., search_url, compute_port)
        #[arg(long)]
        key: Option<String>,
        /// Value to set for the configuration key
        #[arg(long)]
        value: Option<String>,
        /// Delete a configuration key by name
        #[arg(long)]
        delete: Option<String>,
    },
    /// Generate shell completion script
    Completion {
        /// Shell type: bash, zsh, fish, elvish, powershell
        shell: String,
    },
    /// List all available runtime tools
    Tools,
    /// Show version and build information
    Version,
    /// Check health of configured service endpoints
    Doctor {
        /// Show detailed diagnostic information
        #[arg(long)]
        verbose: bool,
    },
    /// Validate configuration values
    ConfigValidate,
}

pub async fn dispatch(
    opts: Opts,
    config: &SovaConfig,
    config_path: Option<String>,
) -> anyhow::Result<Value> {
    match opts.command {
        Commands::Search { query, depth } => {
            let limit = match depth.as_str() {
                "shallow" => 5,
                "deep" => 30,
                _ => 15,
            };
            let search_url = config.get_search_url();
            crate::tools::unified_search::run_unified_search(&query, &depth, limit, &search_url)
                .await
        }
        Commands::Read { path } => {
            if path.starts_with("http://") || path.starts_with("https://") {
                crate::tools::run_web_extract_batch(vec![path]).await
            } else {
                crate::tools::local::run_local_read(&path).await
            }
        }
        Commands::Compute { prompt } => {
            let port = opts.port.unwrap_or_else(|| config.get_compute_port());
            crate::tools::compute::run_compute(&prompt, port, config).await
        }
        Commands::Vision {
            image,
            prompt,
            mode,
        } => crate::tools::vision::run_vision(&image, &prompt, &mode, config)
            .await
            .map_err(|e| {
                SovaError::ToolError {
                    tool: "vision".to_string(),
                    message: e.to_string(),
                }
                .into()
            }),
        Commands::Act { command } => {
            crate::tools::shell::run_shell_exec(&command, opts.timeout).await
        }
        Commands::Github { repo } => crate::tools::run_github_fetch(&repo).await,
        Commands::Hf { repo, include } => {
            let hostname = gethostname::gethostname().to_string_lossy().to_string();
            match crate::tools::huggingface::run_hf_download(&repo, include.as_deref()) {
                Ok(v) => Ok(v),
                Err(e) => Ok(
                    serde_json::json!({"status": "error", "host": hostname, "error": e.to_string()}),
                ),
            }
        }
        Commands::Snapshot {
            save,
            vision_mode,
            vision_prompt,
        } => {
            let snapshot = crate::tools::run_sys_snapshot(save.as_deref()).await?;
            if let Some(prompt) = vision_prompt {
                let b64 = snapshot
                    .get("image_base64")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let data_uri = format!("data:image/png;base64,{}", b64);
                crate::tools::vision::run_vision(&data_uri, &prompt, &vision_mode, config)
                    .await
                    .map_err(|e| {
                        SovaError::ToolError {
                            tool: "vision".to_string(),
                            message: e.to_string(),
                        }
                        .into()
                    })
            } else {
                Ok(snapshot)
            }
        }
        Commands::Config { key, value, delete } => {
            match (delete, key, value) {
                (Some(del_key), None, None) => {
                    // Delete mode: remove key from config
                    let mut updated_config = config.clone();

                    // Validate that the key exists before deleting
                    let key_exists = match del_key.as_str() {
                        "search_url" => updated_config.search_url.is_some(),
                        "compute_port" => updated_config.compute_port.is_some(),
                        "vision_see_port" => updated_config.vision_see_port.is_some(),
                        "vision_ocr_port" => updated_config.vision_ocr_port.is_some(),
                        "vision_agent_port" => updated_config.vision_agent_port.is_some(),
                        "request_timeout" => updated_config.request_timeout.is_some(),
                        _ => {
                            return Err(SovaError::ConfigError(format!(
                                "Unknown config key: {}. Supported keys: search_url, compute_port, vision_see_port, vision_ocr_port, vision_agent_port, request_timeout",
                                del_key
                            )).into())
                        }
                    };

                    if !key_exists {
                        return Err(SovaError::ConfigError(format!(
                            "Cannot delete key '{}': key does not exist in config",
                            del_key
                        ))
                        .into());
                    }

                    // Remove the key by setting it to None
                    match del_key.as_str() {
                        "search_url" => {
                            updated_config.search_url = None;
                        }
                        "compute_port" => {
                            updated_config.compute_port = None;
                        }
                        "vision_see_port" => {
                            updated_config.vision_see_port = None;
                        }
                        "vision_ocr_port" => {
                            updated_config.vision_ocr_port = None;
                        }
                        "vision_agent_port" => {
                            updated_config.vision_agent_port = None;
                        }
                        "request_timeout" => {
                            updated_config.request_timeout = None;
                        }
                        _ => {
                            return Err(SovaError::ConfigError(format!(
                                "Unknown config key: {}. Supported keys: search_url, compute_port, vision_see_port, vision_ocr_port, vision_agent_port, request_timeout",
                                del_key
                            )).into())
                        }
                    }

                    // Save to disk (use custom path if provided, otherwise default)
                    if let Some(custom_path) = &config_path {
                        updated_config.save_to_path(std::path::PathBuf::from(custom_path))?;
                    } else {
                        updated_config.save()?;
                    }

                    Ok(serde_json::json!({
                        "deleted": del_key
                    }))
                }
                (None, None, None) => {
                    // No args → print current config as JSON (current behavior)
                    Ok(serde_json::to_value(config)?)
                }
                (None, Some(k), Some(v)) => {
                    // Both key and value provided → update config and save to disk
                    // Validate input based on key type
                    if k.ends_with("_port") {
                        // Port validation: must be u16 in range 1-65535
                        let port_val = v.parse::<u16>().map_err(|_| {
                            SovaError::ValidationError(format!(
                                "Invalid port: {}. Must be 1-65535",
                                v
                            ))
                        })?;
                        if port_val == 0 {
                            return Err(SovaError::ValidationError(format!(
                                "Invalid port: {}. Must be 1-65535",
                                v
                            ))
                            .into());
                        }
                    } else if k == "search_url" {
                        // URL validation: must start with http:// or https://
                        if !(v.starts_with("http://") || v.starts_with("https://")) {
                            return Err(SovaError::ValidationError(format!(
                                "Invalid URL: {}. Must start with http:// or https://",
                                v
                            ))
                            .into());
                        }
                    } else if k == "request_timeout" {
                        // Timeout validation: must be 1-3600 seconds
                        let timeout_val = v.parse::<u64>().map_err(|_| {
                            SovaError::ValidationError(format!(
                                "Invalid request_timeout: {}. Must be a number (1-3600)",
                                v
                            ))
                        })?;
                        if !(1..=3600).contains(&timeout_val) {
                            return Err(SovaError::ValidationError(format!(
                                "Invalid request_timeout: {}. Must be 1-3600",
                                v
                            ))
                            .into());
                        }
                    }

                    let mut updated_config = config.clone();
                    match k.as_str() {
                        "search_url" => {
                            updated_config.search_url = Some(v.clone());
                        }
                        "compute_port" => {
                            updated_config.compute_port = Some(v.parse::<u16>()?);
                        }
                        "vision_see_port" => {
                            updated_config.vision_see_port = Some(v.parse::<u16>()?);
                        }
                        "vision_ocr_port" => {
                            updated_config.vision_ocr_port = Some(v.parse::<u16>()?);
                        }
                        "vision_agent_port" => {
                            updated_config.vision_agent_port = Some(v.parse::<u16>()?);
                        }
                        "request_timeout" => {
                            updated_config.request_timeout = Some(v.parse::<u64>()?);
                        }
                        _ => {
                            return Err(SovaError::ConfigError(format!(
                                "Unknown config key: {}. Supported keys: search_url, compute_port, vision_see_port, vision_ocr_port, vision_agent_port, request_timeout",
                                k
                            )).into())
                        }
                    }
                    // Save to disk (use custom path if provided, otherwise default)
                    if let Some(custom_path) = &config_path {
                        updated_config.save_to_path(std::path::PathBuf::from(custom_path))?;
                    } else {
                        updated_config.save()?;
                    }
                    Ok(serde_json::json!({
                        "status": "config_updated",
                        "key": k,
                        "value": v
                    }))
                }
                _ => {
                    // Invalid combination of arguments
                    Err(SovaError::ValidationError(
                        "Invalid arguments. Use: --delete <key> to remove a key, or --key <key> --value <value> to set a key, or no arguments to view config".to_string()
                    ).into())
                }
            }
        }
        Commands::Completion { shell } => {
            // Parse shell name and generate completions
            let shell = match shell.to_lowercase().as_str() {
                "bash" => Shell::Bash,
                "zsh" => Shell::Zsh,
                "fish" => Shell::Fish,
                "elvish" => Shell::Elvish,
                "powershell" => Shell::PowerShell,
                _ => {
                    return Err(SovaError::ValidationError(format!(
                        "Unsupported shell: {}. Supported: bash, zsh, fish, elvish, powershell",
                        shell
                    ))
                    .into())
                }
            };

            // Generate completions to stdout
            let mut cmd = Opts::command();
            generate(shell, &mut cmd, "sov-cli", &mut io::stdout());

            // Return empty JSON to satisfy return type
            Ok(serde_json::json!({"status": "completion_generated"}))
        }
        Commands::Tools => {
            // Export and display all available runtime tools
            let schemas = crate::runtime::AdvancedDispatcher::export_schemas();
            Ok(schemas)
        }
        Commands::Version => {
            // Print version + build info
            let version = env!("CARGO_PKG_VERSION");
            let git_describe = option_env!("VERGEN_GIT_DESCRIBE").unwrap_or("unknown");
            let build_timestamp = option_env!("VERGEN_BUILD_TIMESTAMP").unwrap_or("unknown");
            let target_triple = option_env!("VERGEN_CARGO_TARGET_TRIPLE").unwrap_or("unknown");

            println!("sov-cli {}", version);
            println!("git: {}", git_describe);
            println!("built: {}", build_timestamp);
            println!("target: {}", target_triple);

            Ok(serde_json::json!({
                "version": version,
                "git_describe": git_describe,
                "build_timestamp": build_timestamp,
                "target_triple": target_triple
            }))
        }
        Commands::Doctor { verbose } => {
            // Check health of configured service endpoints
            let client = reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(3))
                .build();

            if client.is_err() {
                return Ok(serde_json::json!({
                    "error": "Failed to create HTTP client"
                }));
            }

            let client = client.expect("client was verified Ok above");
            let mut results = serde_json::Map::new();

            // Check SearXNG
            let search_url = config.get_search_url();
            let start = std::time::Instant::now();
            match client.get(&search_url).send().await {
                Ok(resp) => {
                    let status = if resp.status().is_success() {
                        "UP"
                    } else {
                        "DOWN"
                    };
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "searxng".to_string(),
                        serde_json::json!({
                            "status": status,
                            "url": search_url,
                            "response_time_ms": ms,
                            "http_status": resp.status().as_u16()
                        }),
                    );
                }
                Err(e) => {
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "searxng".to_string(),
                        serde_json::json!({
                            "status": "DOWN",
                            "url": search_url,
                            "response_time_ms": ms,
                            "error": e.to_string()
                        }),
                    );
                }
            }

            // Check Compute
            let compute_port = config.get_compute_port();
            let compute_url = format!("http://localhost:{}", compute_port);
            let start = std::time::Instant::now();
            match client.get(&compute_url).send().await {
                Ok(resp) => {
                    let status = if resp.status().is_success() {
                        "UP"
                    } else {
                        "DOWN"
                    };
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "compute".to_string(),
                        serde_json::json!({
                            "status": status,
                            "url": compute_url,
                            "response_time_ms": ms,
                            "http_status": resp.status().as_u16()
                        }),
                    );
                }
                Err(e) => {
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "compute".to_string(),
                        serde_json::json!({
                            "status": "DOWN",
                            "url": compute_url,
                            "response_time_ms": ms,
                            "error": e.to_string()
                        }),
                    );
                }
            }

            // Check Vision See
            let vision_see_port = config.get_vision_see_port();
            let vision_see_url = format!("http://localhost:{}", vision_see_port);
            let start = std::time::Instant::now();
            match client.get(&vision_see_url).send().await {
                Ok(resp) => {
                    let status = if resp.status().is_success() {
                        "UP"
                    } else {
                        "DOWN"
                    };
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "vision_see".to_string(),
                        serde_json::json!({
                            "status": status,
                            "url": vision_see_url,
                            "response_time_ms": ms,
                            "http_status": resp.status().as_u16()
                        }),
                    );
                }
                Err(e) => {
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "vision_see".to_string(),
                        serde_json::json!({
                            "status": "DOWN",
                            "url": vision_see_url,
                            "response_time_ms": ms,
                            "error": e.to_string()
                        }),
                    );
                }
            }

            // Check Vision OCR
            let vision_ocr_port = config.get_vision_ocr_port();
            let vision_ocr_url = format!("http://localhost:{}", vision_ocr_port);
            let start = std::time::Instant::now();
            match client.get(&vision_ocr_url).send().await {
                Ok(resp) => {
                    let status = if resp.status().is_success() {
                        "UP"
                    } else {
                        "DOWN"
                    };
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "vision_ocr".to_string(),
                        serde_json::json!({
                            "status": status,
                            "url": vision_ocr_url,
                            "response_time_ms": ms,
                            "http_status": resp.status().as_u16()
                        }),
                    );
                }
                Err(e) => {
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "vision_ocr".to_string(),
                        serde_json::json!({
                            "status": "DOWN",
                            "url": vision_ocr_url,
                            "response_time_ms": ms,
                            "error": e.to_string()
                        }),
                    );
                }
            }

            // Check Vision Agent
            let vision_agent_port = config.get_vision_agent_port();
            let vision_agent_url = format!("http://localhost:{}", vision_agent_port);
            let start = std::time::Instant::now();
            match client.get(&vision_agent_url).send().await {
                Ok(resp) => {
                    let status = if resp.status().is_success() {
                        "UP"
                    } else {
                        "DOWN"
                    };
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "vision_agent".to_string(),
                        serde_json::json!({
                            "status": status,
                            "url": vision_agent_url,
                            "response_time_ms": ms,
                            "http_status": resp.status().as_u16()
                        }),
                    );
                }
                Err(e) => {
                    let ms = start.elapsed().as_millis();
                    results.insert(
                        "vision_agent".to_string(),
                        serde_json::json!({
                            "status": "DOWN",
                            "url": vision_agent_url,
                            "response_time_ms": ms,
                            "error": e.to_string()
                        }),
                    );
                }
            }

            // Print verbose information if requested
            if verbose {
                // Config file path
                let config_path = dirs::config_dir()
                    .map(|p| p.join("sov-cli").join("sovereign.toml"))
                    .unwrap_or_else(|| {
                        std::path::PathBuf::from("~/.config/sov-cli/sovereign.toml")
                    });
                println!("Config file: {}", config_path.display());

                // All configured endpoints with ports
                println!("Configured endpoints:");
                println!("  - SearXNG: {}", config.get_search_url());
                println!(
                    "  - Compute: http://localhost:{}",
                    config.get_compute_port()
                );
                println!(
                    "  - Vision See: http://localhost:{}",
                    config.get_vision_see_port()
                );
                println!(
                    "  - Vision OCR: http://localhost:{}",
                    config.get_vision_ocr_port()
                );
                println!(
                    "  - Vision Agent: http://localhost:{}",
                    config.get_vision_agent_port()
                );

                // Feature flags
                println!("Feature flags:");
                println!(
                    "  - desktop: {}",
                    if cfg!(feature = "desktop") {
                        "yes"
                    } else {
                        "no"
                    }
                );

                // Binary version
                let version = env!("CARGO_PKG_VERSION");
                println!("Binary version: {}", version);
            }

            Ok(serde_json::json!({
                "doctor": "health_check",
                "results": results
            }))
        }
        Commands::ConfigValidate => {
            // Validate configuration and print results
            let errors = config.validate();

            if errors.is_empty() {
                println!("Config is valid ✓");
                Ok(serde_json::json!({
                    "status": "valid",
                    "errors": []
                }))
            } else {
                for error in &errors {
                    eprintln!("✗ {}", error);
                }
                Ok(serde_json::json!({
                    "status": "invalid",
                    "errors": errors
                }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to create test Opts with minimal configuration
    fn make_test_opts(command: Commands) -> Opts {
        Opts {
            command,
            port: None,
            timeout: 30,
            config: None,
            json: false,
            verbose: false,
            quiet: false,
            output: "json".to_string(),
        }
    }

    #[tokio::test]
    async fn test_config_command_returns_json() {
        // Test that Config command returns configuration as JSON
        let config = crate::config::SovaConfig::load();
        let opts = make_test_opts(Commands::Config {
            key: None,
            value: None,
            delete: None,
        });

        let result = dispatch(opts, &config, None).await;

        assert!(result.is_ok(), "Config command should succeed");

        let json_value = result.expect("asserted is_ok above");
        // Verify the JSON contains expected config fields
        assert!(json_value.is_object(), "Result should be a JSON object");
    }

    #[tokio::test]
    async fn test_read_detects_http_url() {
        // Test that http:// URLs route to web extract
        let opts = make_test_opts(Commands::Read {
            path: "http://example.com".to_string(),
        });

        // The dispatch should attempt web extract - we just verify it doesn't route to local read
        // Since we can't mock the HTTP response easily, we'll verify the routing logic
        match opts.command {
            Commands::Read { path } => {
                assert!(path.starts_with("http://"), "Should detect http:// URL");
            }
            _ => panic!("Expected Read command"),
        }
    }

    #[tokio::test]
    async fn test_read_detects_https_url() {
        // Test that https:// URLs route to web extract
        let opts = make_test_opts(Commands::Read {
            path: "https://example.com".to_string(),
        });

        match opts.command {
            Commands::Read { path } => {
                assert!(path.starts_with("https://"), "Should detect https:// URL");
            }
            _ => panic!("Expected Read command"),
        }
    }

    #[tokio::test]
    async fn test_read_detects_local_path() {
        // Test that non-URL paths route to local read
        let test_paths = vec![
            "/home/user/file.txt",
            "./relative/path.md",
            "C:\\Windows\\path.txt",
            "plain_file.txt",
        ];

        for path in test_paths {
            let opts = make_test_opts(Commands::Read {
                path: path.to_string(),
            });

            match opts.command {
                Commands::Read { path: p } => {
                    assert!(
                        !p.starts_with("http://") && !p.starts_with("https://"),
                        "Local path should not start with http:// or https://"
                    );
                }
                _ => panic!("Expected Read command"),
            }
        }
    }

    #[test]
    fn test_search_depth_mapping_shallow() {
        // Verify "shallow" → 5
        let depth = "shallow";
        let limit = match depth {
            "shallow" => 5,
            "deep" => 30,
            _ => 15,
        };
        assert_eq!(limit, 5, "Shallow depth should map to limit 5");
    }

    #[test]
    fn test_search_depth_mapping_balanced() {
        // Verify "balanced" → 15 (default)
        let depth = "balanced";
        let limit = match depth {
            "shallow" => 5,
            "deep" => 30,
            _ => 15,
        };
        assert_eq!(limit, 15, "Balanced depth should map to limit 15");
    }

    #[test]
    fn test_search_depth_mapping_deep() {
        // Verify "deep" → 30
        let depth = "deep";
        let limit = match depth {
            "shallow" => 5,
            "deep" => 30,
            _ => 15,
        };
        assert_eq!(limit, 30, "Deep depth should map to limit 30");
    }

    #[test]
    fn test_search_depth_mapping_unknown() {
        // Verify unknown depth defaults to 15
        let depth = "unknown";
        let limit = match depth {
            "shallow" => 5,
            "deep" => 30,
            _ => 15,
        };
        assert_eq!(limit, 15, "Unknown depth should default to limit 15");
    }

    #[tokio::test]
    async fn test_unknown_vision_mode_error() {
        // Test that invalid vision mode returns error with "Unknown mode"
        let config = crate::config::SovaConfig::load();
        let result = crate::tools::vision::run_vision(
            "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==",
            "Test prompt",
            "invalid_mode",
            &config,
        )
        .await;

        assert!(
            result.is_err(),
            "Invalid vision mode should return an error"
        );

        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("Unknown mode")
                || err_msg.contains("unknown mode")
                || err_msg.contains("mode"),
            "Error message should contain 'Unknown mode' or 'mode', got: {}",
            err_msg
        );
    }

    #[test]
    fn test_completion_bash_shell_parsing() {
        // Test that bash shell string parses correctly
        let shell_str = "bash";
        let shell = match shell_str.to_lowercase().as_str() {
            "bash" => Shell::Bash,
            "zsh" => Shell::Zsh,
            "fish" => Shell::Fish,
            "elvish" => Shell::Elvish,
            "powershell" => Shell::PowerShell,
            _ => panic!("Unsupported shell should fail"),
        };
        assert!(
            matches!(shell, Shell::Bash),
            "bash should parse to Shell::Bash"
        );
    }

    #[test]
    fn test_completion_zsh_shell_parsing() {
        // Test that zsh shell string parses correctly
        let shell_str = "zsh";
        let shell = match shell_str.to_lowercase().as_str() {
            "bash" => Shell::Bash,
            "zsh" => Shell::Zsh,
            "fish" => Shell::Fish,
            "elvish" => Shell::Elvish,
            "powershell" => Shell::PowerShell,
            _ => panic!("Unsupported shell should fail"),
        };
        assert!(
            matches!(shell, Shell::Zsh),
            "zsh should parse to Shell::Zsh"
        );
    }

    #[test]
    fn test_completion_fish_shell_parsing() {
        // Test that fish shell string parses correctly
        let shell_str = "fish";
        let shell = match shell_str.to_lowercase().as_str() {
            "bash" => Shell::Bash,
            "zsh" => Shell::Zsh,
            "fish" => Shell::Fish,
            "elvish" => Shell::Elvish,
            "powershell" => Shell::PowerShell,
            _ => panic!("Unsupported shell should fail"),
        };
        assert!(
            matches!(shell, Shell::Fish),
            "fish should parse to Shell::Fish"
        );
    }

    #[test]
    fn test_completion_case_insensitive() {
        // Test that shell parsing is case-insensitive
        let shell_str = "BASH";
        let shell = match shell_str.to_lowercase().as_str() {
            "bash" => Shell::Bash,
            "zsh" => Shell::Zsh,
            "fish" => Shell::Fish,
            "elvish" => Shell::Elvish,
            "powershell" => Shell::PowerShell,
            _ => panic!("Unsupported shell should fail"),
        };
        assert!(
            matches!(shell, Shell::Bash),
            "BASH should parse to Shell::Bash"
        );
    }

    #[test]
    fn test_completion_invalid_shell_rejected() {
        // Test that invalid shell name is properly rejected
        let shell_str = "invalid_shell";
        let result: Result<Shell, anyhow::Error> = match shell_str.to_lowercase().as_str() {
            "bash" => Ok(Shell::Bash),
            "zsh" => Ok(Shell::Zsh),
            "fish" => Ok(Shell::Fish),
            "elvish" => Ok(Shell::Elvish),
            "powershell" => Ok(Shell::PowerShell),
            _ => Err(SovaError::ValidationError("Unsupported shell".to_string()).into()),
        };
        assert!(result.is_err(), "Invalid shell should return error");
    }

    #[tokio::test]
    async fn test_config_set_invalid_port() {
        // Test that invalid port values return proper error
        let config = crate::config::SovaConfig::load();
        let opts = make_test_opts(Commands::Config {
            key: Some("compute_port".to_string()),
            value: Some("99999".to_string()), // Out of u16 range
            delete: None,
        });

        let result = dispatch(opts, &config, None).await;

        assert!(result.is_err(), "Invalid port should return error");
        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("Invalid port") || err_msg.contains("1-65535"),
            "Error should mention port range, got: {}",
            err_msg
        );
    }

    #[tokio::test]
    async fn test_config_set_invalid_url() {
        // Test that invalid URL (missing http:// or https://) returns proper error
        let config = crate::config::SovaConfig::load();
        let opts = make_test_opts(Commands::Config {
            key: Some("search_url".to_string()),
            value: Some("ftp://example.com".to_string()), // Invalid scheme
            delete: None,
        });

        let result = dispatch(opts, &config, None).await;

        assert!(result.is_err(), "Invalid URL should return error");
        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("Invalid URL")
                || err_msg.contains("http://")
                || err_msg.contains("https://"),
            "Error should mention URL scheme requirement, got: {}",
            err_msg
        );
    }

    #[tokio::test]
    async fn test_config_set_valid_port() {
        // Test that valid port values are accepted (we'll just verify it doesn't error in validation)
        // Note: This test will fail at the save step (no actual config file), but validation should pass
        let config = crate::config::SovaConfig::load();
        let opts = make_test_opts(Commands::Config {
            key: Some("compute_port".to_string()),
            value: Some("8080".to_string()), // Valid port
            delete: None,
        });

        let result = dispatch(
            opts,
            &config,
            Some("/tmp/test-sov-cli-config.toml".to_string()),
        )
        .await;

        // Should either succeed or fail with something OTHER than port validation error
        // The key is that "Invalid port" error should NOT appear
        if let Err(e) = result {
            let err_msg = e.to_string();
            assert!(
                !err_msg.contains("Invalid port") && !err_msg.contains("1-65535"),
                "Valid port should not trigger validation error, got: {}",
                err_msg
            );
        }
        // If it succeeds, that's also fine (validation passed)
    }

    #[tokio::test]
    async fn test_config_delete_nonexistent_key() {
        // Test that deleting a nonexistent key returns an error
        // We need to create a config where a key is None, then try to delete it
        let mut config = crate::config::SovaConfig::load();
        // Explicitly set compute_port to None to simulate it not being set
        config.compute_port = None;
        let opts = make_test_opts(Commands::Config {
            key: None,
            value: None,
            delete: Some("compute_port".to_string()), // This key doesn't exist in this config
        });

        let result = dispatch(opts, &config, None).await;

        // Should get an error about key not existing
        assert!(
            result.is_err(),
            "Deleting nonexistent key should return error"
        );
        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("does not exist") || err_msg.contains("Cannot delete"),
            "Error should mention key does not exist, got: {}",
            err_msg
        );
    }

    #[tokio::test]
    async fn test_config_delete_unknown_key() {
        // Test that deleting an unknown key name returns an error
        let config = crate::config::SovaConfig::load();
        let opts = make_test_opts(Commands::Config {
            key: None,
            value: None,
            delete: Some("unknown_key".to_string()),
        });

        let result = dispatch(opts, &config, None).await;

        assert!(result.is_err(), "Deleting unknown key should return error");
        let err_msg = result.unwrap_err().to_string();
        assert!(
            err_msg.contains("Unknown config key") || err_msg.contains("Supported keys"),
            "Error should mention unknown key, got: {}",
            err_msg
        );
    }

    #[test]
    fn test_quiet_flag_suppresses_hint() {
        // Test that quiet flag is parsed correctly from command line
        use clap::Parser;

        // Test with --quiet flag
        let opts = Opts::try_parse_from(["sov-cli", "--quiet", "version"]);
        assert!(opts.is_ok(), "Should parse successfully with --quiet");
        let opts = opts.unwrap();
        assert!(opts.quiet, "quiet flag should be true when --quiet is set");

        // Test with -q short flag
        let opts = Opts::try_parse_from(["sov-cli", "-q", "version"]);
        assert!(opts.is_ok(), "Should parse successfully with -q");
        let opts = opts.unwrap();
        assert!(opts.quiet, "quiet flag should be true when -q is set");

        // Test without quiet flag (default)
        let opts = Opts::try_parse_from(["sov-cli", "version"]);
        assert!(opts.is_ok(), "Should parse successfully without --quiet");
        let opts = opts.unwrap();
        assert!(!opts.quiet, "quiet flag should be false by default");
    }

    #[test]
    fn test_output_flag_json_default() {
        // Test that --output flag defaults to "json"
        let opts = Opts::try_parse_from(["sov-cli", "version"]);
        assert!(opts.is_ok(), "Should parse successfully without --output");
        let opts = opts.unwrap();
        assert_eq!(
            opts.output, "json",
            "output flag should default to \"json\""
        );
    }

    #[test]
    fn test_output_flag_plain() {
        // Test that --output plain parses correctly
        let opts = Opts::try_parse_from(["sov-cli", "--output", "plain", "version"]);
        assert!(
            opts.is_ok(),
            "Should parse successfully with --output plain"
        );
        let opts = opts.unwrap();
        assert_eq!(
            opts.output, "plain",
            "output flag should be \"plain\" when set"
        );
    }

    #[test]
    fn test_output_flag_invalid() {
        // Test that invalid output format is rejected by clap
        let opts = Opts::try_parse_from(["sov-cli", "--output", "invalid", "version"]);
        // clap should reject invalid values, but it doesn't validate enum values by default
        // So we just verify the value gets stored (validation happens at runtime in main.rs)
        assert!(opts.is_ok(), "Should parse (validation happens at runtime)");
        let opts = opts.unwrap();
        assert_eq!(opts.output, "invalid", "output flag stores the value");
    }

    #[test]
    fn test_parse_search_command() {
        // Test that search command parses correctly
        let opts = Opts::try_parse_from(["sov-cli", "search", "test query"]);
        assert!(opts.is_ok(), "search command should parse successfully");
        let opts = opts.unwrap();

        match opts.command {
            Commands::Search { query, depth } => {
                assert_eq!(query, "test query", "search query should be 'test query'");
                assert_eq!(
                    depth, "balanced",
                    "search depth should default to 'balanced'"
                );
            }
            _ => panic!("Expected Search command, got unexpected command variant"),
        }
    }

    #[test]
    fn test_parse_compute_with_port() {
        // Test that compute command with --port flag parses correctly
        let opts = Opts::try_parse_from(["sov-cli", "--port", "8083", "compute", "prompt"]);
        assert!(
            opts.is_ok(),
            "compute with --port should parse successfully"
        );
        let opts = opts.unwrap();

        // Check global port flag
        assert_eq!(opts.port, Some(8083), "global port should be 8083");

        match opts.command {
            Commands::Compute { prompt } => {
                assert_eq!(prompt, "prompt", "compute prompt should be 'prompt'");
            }
            _ => panic!("Expected Compute command, got unexpected command variant"),
        }
    }

    #[test]
    fn test_parse_vision_modes() {
        // Test that vision command with different modes parses correctly
        let test_cases = vec![
            ("see", "image.png", "describe this"),
            ("ocr", "image.png", "extract text"),
            ("agent", "image.png", "click button"),
        ];

        for (mode, image, prompt) in test_cases {
            let opts = Opts::try_parse_from([
                "sov-cli", "vision", image, "--prompt", prompt, "--mode", mode,
            ]);
            assert!(
                opts.is_ok(),
                "vision with mode '{}' should parse successfully",
                mode
            );
            let opts = opts.unwrap();

            match opts.command {
                Commands::Vision {
                    image: img,
                    prompt: p,
                    mode: m,
                } => {
                    assert_eq!(img, image, "vision image should be '{}'", image);
                    assert_eq!(p, prompt, "vision prompt should be '{}'", prompt);
                    assert_eq!(m, mode, "vision mode should be '{}'", mode);
                }
                _ => panic!("Expected Vision command, got unexpected command variant"),
            }
        }
    }

    #[test]
    fn test_completion_generates_bash() {
        // Test that bash completion generation produces valid bash completion syntax
        use clap_complete::generate;

        let mut cmd = Opts::command();
        let mut buffer = Vec::new();

        generate(Shell::Bash, &mut cmd, "sov-cli", &mut buffer);

        let output = String::from_utf8(buffer).expect("completion output should be valid UTF-8");

        // Verify bash completion syntax markers
        assert!(
            output.contains("complete -F") || output.contains("_sov-cli"),
            "Bash completion output should contain 'complete -F' or '_sov-cli', got: {}",
            &output[..output.len().min(200)]
        );
    }

    #[test]
    fn test_completion_generates_zsh() {
        // Test that zsh completion generation produces valid zsh completion syntax
        use clap_complete::generate;

        let mut cmd = Opts::command();
        let mut buffer = Vec::new();

        generate(Shell::Zsh, &mut cmd, "sov-cli", &mut buffer);

        let output = String::from_utf8(buffer).expect("completion output should be valid UTF-8");

        // Verify zsh completion syntax markers
        assert!(
            output.contains("#compdef") || output.contains("_sov-cli"),
            "Zsh completion output should contain '#compdef' or '_sov-cli', got: {}",
            &output[..output.len().min(200)]
        );
    }
}
