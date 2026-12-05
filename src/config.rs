use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Configuration structure for sov-cli.
///
/// This struct holds all configuration values for the sov-cli application,
/// including target hosts, service endpoints, and timeout settings.
///
/// # Fields
///
/// * `targets` - HashMap of named target hosts (name -> address)
/// * `search_url` - URL of the SearXNG search instance
/// * `vision_see_port` - Port for the vision-see service
/// * `vision_ocr_port` - Port for the vision-ocr service
/// * `vision_agent_port` - Port for the vision-agent service
/// * `compute_port` - Port for the compute service
/// * `request_timeout` - Timeout for HTTP requests in seconds
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct SovaConfig {
    #[serde(default)]
    pub targets: HashMap<String, String>,

    #[serde(default = "default_search_url")]
    pub search_url: Option<String>,

    #[serde(default = "default_vision_see_port")]
    pub vision_see_port: Option<u16>,

    #[serde(default = "default_vision_ocr_port")]
    pub vision_ocr_port: Option<u16>,

    #[serde(default = "default_vision_agent_port")]
    pub vision_agent_port: Option<u16>,

    #[serde(default = "default_compute_port")]
    pub compute_port: Option<u16>,

    #[serde(default = "default_request_timeout")]
    pub request_timeout: Option<u64>,
}

fn default_search_url() -> Option<String> {
    Some("http://127.0.0.1:8889".to_string())
}

fn default_vision_see_port() -> Option<u16> {
    Some(8086)
}

fn default_vision_ocr_port() -> Option<u16> {
    Some(8086)
}

fn default_vision_agent_port() -> Option<u16> {
    Some(8088)
}

fn default_compute_port() -> Option<u16> {
    Some(8087)
}

fn default_request_timeout() -> Option<u64> {
    Some(30)
}

impl SovaConfig {
    /// Loads configuration from the default config file path.
    ///
    /// The default path is `$HOME/.sov-cli.toml`. If the file doesn't exist
    /// or is invalid, returns a default configuration.
    ///
    /// # Returns
    ///
    /// A `SovaConfig` instance with loaded or default values
    pub fn load() -> Self {
        Self::load_from_path(Self::config_path())
    }

    /// Loads configuration from a specific file path.
    ///
    /// # Arguments
    ///
    /// * `path` - Path to the TOML configuration file
    ///
    /// # Returns
    ///
    /// A `SovaConfig` instance with loaded or default values. Returns default
    /// configuration if the file doesn't exist or parsing fails.
    pub fn load_from_path(path: PathBuf) -> Self {
        if !path.exists() {
            return Self::default_with_targets();
        }

        let content = std::fs::read_to_string(&path).unwrap_or_default();
        match toml::from_str(&content) {
            Ok(cfg) => cfg,
            Err(_) => Self::default_with_targets(),
        }
    }

    /// Returns the default configuration file path.
    ///
    /// # Returns
    ///
    /// A `PathBuf` pointing to `$HOME/.sov-cli.toml` (or `/root/.sov-cli.toml`
    /// if home directory cannot be determined)
    pub fn config_path() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("/root"))
            .join(".sov-cli.toml")
    }

    pub(crate) fn default_with_targets() -> Self {
        let mut targets = HashMap::new();
        targets.insert("local".to_string(), "127.0.0.1".to_string());
        Self {
            targets,
            search_url: default_search_url(),
            vision_see_port: default_vision_see_port(),
            vision_ocr_port: default_vision_ocr_port(),
            vision_agent_port: default_vision_agent_port(),
            compute_port: default_compute_port(),
            request_timeout: default_request_timeout(),
        }
    }

    /// Resolves a named target to its address.
    ///
    /// # Arguments
    ///
    /// * `name` - The name of the target to look up
    ///
    /// # Returns
    ///
    /// `Some(&String)` containing the address if found, `None` otherwise
    pub fn resolve_target(&self, name: &str) -> Option<&String> {
        self.targets.get(name)
    }

    /// Returns all configured targets.
    ///
    /// # Returns
    ///
    /// A reference to the HashMap containing all target names and addresses
    pub fn all_targets(&self) -> &HashMap<String, String> {
        &self.targets
    }

    /// Returns the configured search service URL.
    ///
    /// # Returns
    ///
    /// The search URL as a String. Returns "http://127.0.0.1:8889" if not configured.
    pub fn get_search_url(&self) -> String {
        self.search_url
            .clone()
            .unwrap_or_else(|| "http://127.0.0.1:8889".to_string())
    }

    /// Returns the configured vision-see service port.
    ///
    /// # Returns
    ///
    /// The port number. Returns 8086 if not configured.
    pub fn get_vision_see_port(&self) -> u16 {
        self.vision_see_port.unwrap_or(8086)
    }

    /// Returns the configured vision-ocr service port.
    ///
    /// # Returns
    ///
    /// The port number. Returns 8086 if not configured.
    pub fn get_vision_ocr_port(&self) -> u16 {
        self.vision_ocr_port.unwrap_or(8086)
    }

    /// Returns the configured vision-agent service port.
    ///
    /// # Returns
    ///
    /// The port number. Returns 8088 if not configured.
    pub fn get_vision_agent_port(&self) -> u16 {
        self.vision_agent_port.unwrap_or(8088)
    }

    /// Returns the configured compute service port.
    ///
    /// # Returns
    ///
    /// The port number. Returns 8087 if not configured.
    pub fn get_compute_port(&self) -> u16 {
        self.compute_port.unwrap_or(8087)
    }

    /// Returns the configured request timeout.
    ///
    /// # Returns
    ///
    /// The timeout in seconds. Returns 30 if not configured.
    pub fn get_request_timeout(&self) -> u64 {
        self.request_timeout.unwrap_or(30)
    }

    /// Save the current configuration to the default config path
    pub fn save(&self) -> anyhow::Result<()> {
        self.save_to_path(Self::config_path())
    }

    /// Save the current configuration to a specific path
    pub fn save_to_path(&self, path: PathBuf) -> anyhow::Result<()> {
        let toml_str = toml::to_string_pretty(self).map_err(|e| {
            crate::error::SovaError::SerializationError(format!("TOML serialization failed: {}", e))
        })?;

        // Ensure parent directory exists
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                crate::error::SovaError::ConfigError(format!(
                    "Failed to create config directory: {}",
                    e
                ))
            })?;
        }

        std::fs::write(&path, toml_str).map_err(|e| {
            crate::error::SovaError::ConfigError(format!(
                "Failed to write config to {:?}: {}",
                path, e
            ))
        })?;

        Ok(())
    }

    /// Validates the configuration values.
    ///
    /// Checks that:
    /// - Port values (compute_port, vision_see_port, vision_ocr_port, vision_agent_port) are in range 1-65535
    /// - search_url starts with "http://" or "https://"
    /// - request_timeout > 0
    ///
    /// # Returns
    ///
    /// A Vec of warning/error messages. Empty Vec means the configuration is valid.
    pub fn validate(&self) -> Vec<String> {
        let mut errors = Vec::new();

        // Validate compute_port
        if let Some(port) = self.compute_port {
            if port == 0 {
                errors.push("compute_port cannot be zero".to_string());
            }
        }

        // Validate vision_see_port
        if let Some(port) = self.vision_see_port {
            if port == 0 {
                errors.push("vision_see_port cannot be zero".to_string());
            }
        }

        // Validate vision_ocr_port
        if let Some(port) = self.vision_ocr_port {
            if port == 0 {
                errors.push("vision_ocr_port cannot be zero".to_string());
            }
        }

        // Validate vision_agent_port
        if let Some(port) = self.vision_agent_port {
            if port == 0 {
                errors.push("vision_agent_port cannot be zero".to_string());
            }
        }

        // Validate search_url
        if let Some(ref url) = self.search_url {
            if !url.starts_with("http://") && !url.starts_with("https://") {
                errors.push(format!(
                    "search_url must start with http:// or https://, got: {}",
                    url
                ));
            }
        }

        // Validate request_timeout
        if let Some(timeout) = self.request_timeout {
            if timeout == 0 {
                errors.push("request_timeout must be greater than zero".to_string());
            }
        }

        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_has_all_fields() {
        let config = SovaConfig::default_with_targets();

        // Verify search_url exists
        assert_eq!(config.search_url, Some("http://127.0.0.1:8889".to_string()));

        // Verify vision ports
        assert_eq!(config.vision_see_port, Some(8086));
        assert_eq!(config.vision_ocr_port, Some(8086));
        assert_eq!(config.vision_agent_port, Some(8088));

        // Verify compute_port
        assert_eq!(config.compute_port, Some(8087));

        // Verify request_timeout
        assert_eq!(config.request_timeout, Some(30));
    }

    #[test]
    fn test_config_getters_return_defaults() {
        let config = SovaConfig::default_with_targets();

        assert_eq!(config.get_search_url(), "http://127.0.0.1:8889");
        assert_eq!(config.get_vision_see_port(), 8086);
        assert_eq!(config.get_compute_port(), 8087);
        assert_eq!(config.get_request_timeout(), 30);
    }

    #[test]
    fn test_resolve_target_found() {
        let mut config = SovaConfig::default_with_targets();
        config
            .targets
            .insert("local".to_string(), "127.0.0.1".to_string());

        let result = config.resolve_target("local");
        assert_eq!(result, Some(&"127.0.0.1".to_string()));
    }

    #[test]
    fn test_resolve_target_not_found() {
        let config = SovaConfig::default_with_targets();

        let result = config.resolve_target("nonexistent");
        assert_eq!(result, None);
    }

    #[test]
    fn test_all_targets_returns_hashmap() {
        let config = SovaConfig::default_with_targets();

        let targets = config.all_targets();
        assert!(!targets.is_empty(), "targets map should not be empty");
    }

    #[test]
    fn test_config_round_trip_save_and_load() {
        use tempfile::NamedTempFile;

        // Create a config with custom values
        let mut original_config = SovaConfig::default_with_targets();

        // Set custom values for all fields
        original_config
            .targets
            .insert("custom".to_string(), "127.0.0.1".to_string());
        original_config.search_url = Some("http://custom.search.example.com:9999".to_string());
        original_config.vision_see_port = Some(9090);
        original_config.vision_ocr_port = Some(9091);
        original_config.vision_agent_port = Some(9092);
        original_config.compute_port = Some(9093);
        original_config.request_timeout = Some(120);

        // Create a temp file path for saving
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let temp_path = temp_file.path().to_path_buf();

        // Save the config to the temp path
        original_config
            .save_to_path(temp_path.clone())
            .expect("Failed to save config");

        // Load the config back from the temp path
        let loaded_config = SovaConfig::load_from_path(temp_path);

        // Assert all fields match
        assert_eq!(
            loaded_config.targets.get("custom"),
            original_config.targets.get("custom"),
            "Custom target should match"
        );
        assert_eq!(
            loaded_config.search_url, original_config.search_url,
            "search_url should match"
        );
        assert_eq!(
            loaded_config.vision_see_port, original_config.vision_see_port,
            "vision_see_port should match"
        );
        assert_eq!(
            loaded_config.vision_ocr_port, original_config.vision_ocr_port,
            "vision_ocr_port should match"
        );
        assert_eq!(
            loaded_config.vision_agent_port, original_config.vision_agent_port,
            "vision_agent_port should match"
        );
        assert_eq!(
            loaded_config.compute_port, original_config.compute_port,
            "compute_port should match"
        );
        assert_eq!(
            loaded_config.request_timeout, original_config.request_timeout,
            "request_timeout should match"
        );
    }

    #[test]
    fn test_validate_valid_config() {
        let config = SovaConfig::default_with_targets();
        let errors = config.validate();
        assert!(
            errors.is_empty(),
            "Default config should be valid, got errors: {:?}",
            errors
        );
    }

    #[test]
    fn test_validate_invalid_port_zero() {
        let mut config = SovaConfig::default_with_targets();
        config.compute_port = Some(0);
        let errors = config.validate();
        assert!(
            !errors.is_empty(),
            "Config with compute_port=0 should be invalid"
        );
        assert!(errors.iter().any(|e| e.contains("compute_port")));
    }

    #[test]
    fn test_validate_invalid_port_99999() {
        // Note: u16 max is 65535, so 99999 cannot be represented
        // This test verifies that our validate method handles the validation correctly
        // Since we're using Option<u16>, invalid values like 99999 would fail at compile time
        // Instead, we test that 0 is caught (done above) and that the valid range check works
        let mut config = SovaConfig::default_with_targets();
        config.vision_see_port = Some(0);
        config.vision_ocr_port = Some(0);
        let errors = config.validate();
        assert!(!errors.is_empty(), "Config with port=0 should be invalid");
        assert!(errors.iter().any(|e| e.contains("vision_see_port")));
        assert!(errors.iter().any(|e| e.contains("vision_ocr_port")));
    }

    #[test]
    fn test_validate_invalid_search_url() {
        let mut config = SovaConfig::default_with_targets();
        config.search_url = Some("ftp://invalid.example.com".to_string());
        let errors = config.validate();
        assert!(
            !errors.is_empty(),
            "Config with invalid search_url should be invalid"
        );
        assert!(errors.iter().any(|e| e.contains("search_url")));
    }

    #[test]
    fn test_load_invalid_toml_returns_default() {
        use tempfile::NamedTempFile;

        // Create a temp file with invalid TOML content
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let temp_path = temp_file.path();

        // Write invalid TOML (malformed structure)
        std::fs::write(
            temp_path,
            r#"
# This is invalid TOML - malformed array
search_url = ["unclosed array
compute_port = 8087
"#,
        )
        .expect("Failed to write invalid TOML");

        // Loading invalid TOML should return default config (not crash)
        let loaded_config = SovaConfig::load_from_path(temp_path.to_path_buf());

        // Should get default config, not an error
        assert_eq!(
            loaded_config.compute_port,
            Some(8087),
            "Invalid TOML should return default config"
        );
        assert_eq!(
            loaded_config.search_url,
            Some("http://127.0.0.1:8889".to_string()),
            "Invalid TOML should return default search_url"
        );
    }

    #[test]
    fn test_config_numeric_round_trip() {
        use tempfile::NamedTempFile;

        // Create a temp file for testing
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let temp_path = temp_file.path().to_path_buf();

        // Set numeric values in config
        let mut original_config = SovaConfig::default_with_targets();
        original_config.compute_port = Some(9999);
        original_config.vision_see_port = Some(8888);
        original_config.request_timeout = Some(300);

        // Save config
        original_config
            .save_to_path(temp_path.clone())
            .expect("Failed to save config");

        // Load config back
        let loaded_config = SovaConfig::load_from_path(temp_path);

        // Verify numeric values round-trip correctly
        assert_eq!(
            loaded_config.compute_port, Some(9999),
            "compute_port should round-trip correctly"
        );
        assert_eq!(
            loaded_config.vision_see_port, Some(8888),
            "vision_see_port should round-trip correctly"
        );
        assert_eq!(
            loaded_config.request_timeout, Some(300),
            "request_timeout should round-trip correctly"
        );
    }

    #[test]
    fn test_config_delete_nonexistent_key() {
        // Test that deleting a key that doesn't exist (is None) is handled
        let mut config = SovaConfig::default_with_targets();

        // Start with default config where compute_port is Some(8087)
        assert_eq!(config.compute_port, Some(8087), "Default compute_port should be set");

        // Set compute_port to None (simulating deletion)
        config.compute_port = None;

        // Verify it's now None
        assert_eq!(config.compute_port, None, "compute_port should be None after deletion");

        // Validate should still pass (None ports are allowed - they'll use defaults)
        let errors = config.validate();
        assert!(
            errors.is_empty(),
            "Config with None port should be valid, got errors: {:?}",
            errors
        );
    }

    #[test]
    fn test_config_with_whitespace_and_comments() {
        use tempfile::NamedTempFile;

        // Create a temp file with TOML containing extra whitespace and comments
        let temp_file = NamedTempFile::new().expect("Failed to create temp file");
        let temp_path = temp_file.path().to_path_buf();

        // Write TOML with lots of whitespace and comments
        std::fs::write(
            &temp_path,
            r#"
# ============================================
# This is a test configuration file
# ============================================

# Search service configuration
search_url = "http://custom.search.example.com:9999"    # Custom search URL

# Vision service ports
vision_see_port     =    9090    # Vision see service
vision_ocr_port     =    9091    # Vision OCR service
vision_agent_port   =    9092    # Vision agent service

# Compute service port
compute_port = 9093

# Request timeout in seconds
request_timeout = 120    # 2 minutes

# Targets section
[t]
    # This is intentionally invalid - targets is a HashMap, not a table
    # But toml::from_str should still handle the valid parts above
"#,
        )
        .expect("Failed to write config with whitespace/comments");

        // Load the config - it should parse successfully
        let loaded_config = SovaConfig::load_from_path(temp_path);

        // Verify all values were parsed correctly despite whitespace/comments
        assert_eq!(
            loaded_config.search_url,
            Some("http://custom.search.example.com:9999".to_string()),
            "search_url should be parsed correctly"
        );
        assert_eq!(
            loaded_config.vision_see_port, Some(9090),
            "vision_see_port should be parsed correctly"
        );
        assert_eq!(
            loaded_config.vision_ocr_port, Some(9091),
            "vision_ocr_port should be parsed correctly"
        );
        assert_eq!(
            loaded_config.vision_agent_port, Some(9092),
            "vision_agent_port should be parsed correctly"
        );
        assert_eq!(
            loaded_config.compute_port, Some(9093),
            "compute_port should be parsed correctly"
        );
        assert_eq!(
            loaded_config.request_timeout, Some(120),
            "request_timeout should be parsed correctly"
        );
    }
}
