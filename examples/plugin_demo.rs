//! Plugin Development Example
//!
//! This example demonstrates how to develop plugins for sov-cli, using the current
//! tool registration mechanism as the plugin interface. While sov-cli doesn't have
//! a dynamic plugin loading system yet, the tool registration pattern serves as
//! the foundation for extensibility.
//!
//! Usage:
//!   cargo run --example plugin_demo

use serde_json::json;
use std::collections::HashMap;

// ==========================================
// Step 1: Defining a Plugin Interface
// ==========================================
//
// A plugin is defined by its lifecycle hooks and tool interface.
// The plugin system follows a trait-based design for extensibility.

/// Plugin lifecycle stages
///
/// Plugins go through a well-defined lifecycle:
/// 1. Initialization (setup resources, validate config)
/// 2. Registration (register tools with the runtime)
/// 3. Execution (handle tool invocations)
/// 4. Cleanup (release resources)

#[derive(Debug, Clone, PartialEq)]
pub enum PluginStatus {
    /// Plugin is initialized and ready
    Ready,
    /// Plugin failed to initialize
    Failed(String),
    /// Plugin is disabled
    Disabled,
}

/// Plugin metadata for identification and versioning
#[derive(Debug, Clone)]
pub struct PluginMetadata {
    /// Unique plugin identifier (e.g., "weather-plugin")
    pub name: String,
    /// Human-readable description
    pub description: String,
    /// Plugin version (semver)
    pub version: String,
    /// Plugin author
    pub author: String,
    /// Minimum sov-cli version required
    pub min_sov_version: String,
}

/// Plugin trait defining the lifecycle interface
///
/// All plugins must implement this trait to integrate with sov-cli.
/// In a full implementation, this would use dynamic loading via libloading/dlopen.
pub trait Plugin: Send + Sync {
    /// Get plugin metadata
    fn metadata(&self) -> &PluginMetadata;

    /// Initialize the plugin with optional configuration
    ///
    /// This is called once when the plugin is first loaded.
    /// Return an error to prevent plugin activation.
    fn init(&mut self, config: Option<&serde_json::Value>) -> Result<(), String>;

    /// Register the plugin's tools with the runtime
    ///
    /// Returns a map of tool names to their schemas.
    /// These schemas are exported for AI agent integration.
    fn register_tools(&self) -> HashMap<String, serde_json::Value>;

    /// Execute a tool call
    ///
    /// Called when an AI agent or user invokes a tool from this plugin.
    fn execute(
        &self,
        tool_name: &str,
        params: serde_json::Value,
    ) -> futures::future::BoxFuture<'static, Result<serde_json::Value, String>>;

    /// Cleanup plugin resources
    ///
    /// Called when sov-cli shuts down or the plugin is unloaded.
    /// This is a good place to close connections, save state, etc.
    fn cleanup(&mut self) -> Result<(), String>;

    /// Get current plugin status
    fn status(&self) -> &PluginStatus;
}

// ==========================================
// Step 2: Implementing Plugin Lifecycle Hooks
// ==========================================

/// Example Plugin: Weather Service Plugin
///
/// This plugin provides weather information tools.
/// It demonstrates the full plugin lifecycle.
struct WeatherPlugin {
    metadata: PluginMetadata,
    status: PluginStatus,
    api_key: Option<String>,
    base_url: String,
}

impl WeatherPlugin {
    /// Create a new weather plugin instance
    fn new() -> Self {
        Self {
            metadata: PluginMetadata {
                name: "weather-plugin".to_string(),
                description: "Provides weather data and forecasting tools".to_string(),
                version: "1.0.0".to_string(),
                author: "sov-cli ecosystem".to_string(),
                min_sov_version: "2.1.0".to_string(),
            },
            status: PluginStatus::Ready,
            api_key: None,
            base_url: "https://api.weather.example.com".to_string(),
        }
    }
}

impl Default for WeatherPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Plugin for WeatherPlugin {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    /// Initialize hook: validate configuration and setup resources
    fn init(&mut self, config: Option<&serde_json::Value>) -> Result<(), String> {
        println!("[{}] Initializing plugin...", self.metadata.name);

        // Extract and validate configuration
        if let Some(cfg) = config {
            if let Some(key) = cfg.get("api_key").and_then(|k| k.as_str()) {
                if !key.is_empty() {
                    self.api_key = Some(key.to_string());
                    println!("[{}] API key configured", self.metadata.name);
                }
            }

            if let Some(url) = cfg.get("base_url").and_then(|u| u.as_str()) {
                self.base_url = url.to_string();
                println!("[{}] Using custom base URL: {}", self.metadata.name, url);
            }
        }

        // Validate configuration (in production, test API connection here)
        if self.api_key.is_none() {
            println!("[{}] Warning: No API key configured, using mock mode", self.metadata.name);
        }

        self.status = PluginStatus::Ready;
        println!("[{}] Initialization complete", self.metadata.name);
        Ok(())
    }

    /// Register hook: export tool schemas for the runtime
    fn register_tools(&self) -> HashMap<String, serde_json::Value> {
        let mut tools = HashMap::new();

        // Tool 1: Current weather
        tools.insert(
            "weather.current".to_string(),
            json!({
                "type": "function",
                "function": {
                    "name": "weather.current",
                    "description": "Get current weather conditions for a location",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "location": {
                                "type": "string",
                                "description": "City name or coordinates (e.g., 'Tokyo' or '35.6762,139.6503')"
                            },
                            "units": {
                                "type": "string",
                                "enum": ["metric", "imperial"],
                                "description": "Unit system (default: metric)"
                            }
                        },
                        "required": ["location"]
                    }
                }
            }),
        );

        // Tool 2: Weather forecast
        tools.insert(
            "weather.forecast".to_string(),
            json!({
                "type": "function",
                "function": {
                    "name": "weather.forecast",
                    "description": "Get weather forecast for the next N days",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "location": {
                                "type": "string",
                                "description": "City name or coordinates"
                            },
                            "days": {
                                "type": "integer",
                                "description": "Number of days to forecast (1-7)",
                                "minimum": 1,
                                "maximum": 7
                            }
                        },
                        "required": ["location", "days"]
                    }
                }
            }),
        );

        println!("[{}] Registered {} tools", self.metadata.name, tools.len());
        tools
    }

    /// Execution hook: handle tool invocations
    fn execute(
        &self,
        tool_name: &str,
        params: serde_json::Value,
    ) -> futures::future::BoxFuture<'static, Result<serde_json::Value, String>> {
        let plugin_name = self.metadata.name.clone();
        match tool_name {
            "weather.current" => {
                Box::pin(async move {
                    let location = params
                        .get("location")
                        .and_then(|v| v.as_str())
                        .ok_or("Missing required parameter: location")?;

                    let units = params.get("units").and_then(|v| v.as_str()).unwrap_or("metric");

                    // Mock weather data (in production, call actual API)
                    let temp = match location.to_lowercase().as_str() {
                        "tokyo" => 22,
                        "new york" => 15,
                        "london" => 12,
                        _ => 20,
                    };

                    let (temp_val, temp_unit) = match units {
                        "imperial" => {
                            let temp_f = (temp * 9 / 5) + 32;
                            (temp_f, "°F")
                        }
                        _ => (temp, "°C"),
                    };

                    Ok(json!({
                        "location": location,
                        "temperature": format!("{}{}", temp_val, temp_unit),
                        "conditions": "Partly Cloudy",
                        "humidity": "65%",
                        "wind": "10 km/h",
                        "plugin": plugin_name
                    }))
                })
            }
            "weather.forecast" => {
                Box::pin(async move {
                    let location = params
                        .get("location")
                        .and_then(|v| v.as_str())
                        .ok_or("Missing required parameter: location")?;

                    let days = params
                        .get("days")
                        .and_then(|v| v.as_u64())
                        .ok_or("Missing or invalid parameter: days")?;

                    if days > 7 {
                        return Err("days must be between 1 and 7".to_string());
                    }

                    // Mock forecast data
                    let conditions_array = ["Sunny", "Cloudy", "Rainy"];
                    let forecast: Vec<serde_json::Value> = (1..=days)
                        .map(|day| {
                            json!({
                                "day": day,
                                "high": 20 + (day as i32 % 5),
                                "low": 15 + (day as i32 % 3),
                                "conditions": conditions_array[day as usize % 3]
                            })
                        })
                        .collect();

                    Ok(json!({
                        "location": location,
                        "forecast": forecast,
                        "plugin": plugin_name
                    }))
                })
            }
            _ => {
                let tool = tool_name.to_string();
                Box::pin(async move {
                    Err(format!("Unknown tool: {}", tool))
                })
            }
        }
    }

    /// Cleanup hook: release resources
    fn cleanup(&mut self) -> Result<(), String> {
        println!("[{}] Cleaning up plugin...", self.metadata.name);
        // In production: close connections, save state, etc.
        self.status = PluginStatus::Disabled;
        println!("[{}] Cleanup complete", self.metadata.name);
        Ok(())
    }

    fn status(&self) -> &PluginStatus {
        &self.status
    }
}

/// Example Plugin: Database Query Plugin
///
/// This plugin demonstrates a more complex plugin with state management.
struct DatabasePlugin {
    metadata: PluginMetadata,
    status: PluginStatus,
    connection_string: Option<String>,
    connected: bool,
}

impl DatabasePlugin {
    fn new() -> Self {
        Self {
            metadata: PluginMetadata {
                name: "database-plugin".to_string(),
                description: "Provides database query and management tools".to_string(),
                version: "1.2.0".to_string(),
                author: "sov-cli ecosystem".to_string(),
                min_sov_version: "2.1.0".to_string(),
            },
            status: PluginStatus::Ready,
            connection_string: None,
            connected: false,
        }
    }
}

impl Default for DatabasePlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl Plugin for DatabasePlugin {
    fn metadata(&self) -> &PluginMetadata {
        &self.metadata
    }

    fn init(&mut self, config: Option<&serde_json::Value>) -> Result<(), String> {
        println!("[{}] Initializing plugin...", self.metadata.name);

        if let Some(cfg) = config {
            if let Some(conn) = cfg.get("connection_string").and_then(|c| c.as_str()) {
                self.connection_string = Some(conn.to_string());
            }
        }

        // Validate connection string
        if self.connection_string.is_none() {
            return Err("connection_string is required".to_string());
        }

        // Simulate connection
        self.connected = true;
        self.status = PluginStatus::Ready;
        println!("[{}] Connected to database", self.metadata.name);
        Ok(())
    }

    fn register_tools(&self) -> HashMap<String, serde_json::Value> {
        let mut tools = HashMap::new();

        tools.insert(
            "db.query".to_string(),
            json!({
                "type": "function",
                "function": {
                    "name": "db.query",
                    "description": "Execute a SQL query on the database",
                    "parameters": {
                        "type": "object",
                        "properties": {
                            "sql": {
                                "type": "string",
                                "description": "SQL query to execute"
                            },
                            "timeout": {
                                "type": "integer",
                                "description": "Query timeout in seconds (default: 30)"
                            }
                        },
                        "required": ["sql"]
                    }
                }
            }),
        );

        tools
    }

    fn execute(
        &self,
        tool_name: &str,
        params: serde_json::Value,
    ) -> futures::future::BoxFuture<'static, Result<serde_json::Value, String>> {
        let connected = self.connected;
        let plugin_name = self.metadata.name.clone();
        match tool_name {
            "db.query" => Box::pin(async move {
                if !connected {
                    return Err("Not connected to database".to_string());
                }

                let sql = params
                    .get("sql")
                    .and_then(|v| v.as_str())
                    .ok_or("Missing required parameter: sql")?;

                // Mock query execution
                Ok(json!({
                    "sql": sql,
                    "rows_affected": 42,
                    "execution_time_ms": 15,
                    "plugin": plugin_name
                }))
            }),
            _ => {
                let tool = tool_name.to_string();
                Box::pin(async move {
                    Err(format!("Unknown tool: {}", tool))
                })
            }
        }
    }

    fn cleanup(&mut self) -> Result<(), String> {
        println!("[{}] Disconnecting from database...", self.metadata.name);
        self.connected = false;
        self.status = PluginStatus::Disabled;
        Ok(())
    }

    fn status(&self) -> &PluginStatus {
        &self.status
    }
}

// ==========================================
// Step 3: Plugin Manager
// ==========================================
//
/// Manages plugin lifecycle and tool routing
struct PluginManager {
    plugins: HashMap<String, Box<dyn Plugin>>,
    tool_to_plugin: HashMap<String, String>, // tool_name -> plugin_name
}

impl PluginManager {
    /// Create a new plugin manager
    fn new() -> Self {
        Self {
            plugins: HashMap::new(),
            tool_to_plugin: HashMap::new(),
        }
    }

    /// Load and initialize a plugin
    fn load_plugin(&mut self, mut plugin: Box<dyn Plugin>, config: Option<serde_json::Value>) -> Result<(), String> {
        let name = plugin.metadata().name.clone();

        // Initialize the plugin
        plugin.init(config.as_ref())?;

        // Register tools
        let tools = plugin.register_tools();
        for tool_name in tools.keys() {
            self.tool_to_plugin.insert(tool_name.clone(), name.clone());
        }

        self.plugins.insert(name, plugin);
        Ok(())
    }

    /// Get all registered tool schemas
    fn export_schemas(&self) -> Vec<serde_json::Value> {
        let mut schemas = Vec::new();
        for plugin in self.plugins.values() {
            let tools = plugin.register_tools();
            for schema in tools.values() {
                schemas.push(schema.clone());
            }
        }
        schemas
    }

    /// Execute a tool via its plugin
    async fn execute_tool(&self, tool_name: &str, params: serde_json::Value) -> Result<serde_json::Value, String> {
        let plugin_name = self
            .tool_to_plugin
            .get(tool_name)
            .ok_or_else(|| format!("Tool not registered: {}", tool_name))?;

        let plugin = self
            .plugins
            .get(plugin_name)
            .ok_or_else(|| format!("Plugin not found: {}", plugin_name))?;

        plugin.execute(tool_name, params).await
    }

    /// Cleanup all plugins
    fn cleanup_all(&mut self) -> Result<(), String> {
        for (_, mut plugin) in self.plugins.drain() {
            plugin.cleanup()?;
        }
        self.tool_to_plugin.clear();
        Ok(())
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}

// ==========================================
// Step 4: Plugin Configuration
// ==========================================
//
/// Example plugin configuration for sovereign.toml
///
/// In a full implementation, plugins would be configured in the config file:
///
/// [plugins.weather]
/// enabled = true
/// api_key = "your-api-key"
/// base_url = "https://api.weather.example.com"
///
/// [plugins.database]
/// enabled = true
/// connection_string = "postgresql://user:pass@localhost/db"
///
fn example_plugin_configs() -> HashMap<String, serde_json::Value> {
    let mut configs = HashMap::new();

    // Weather plugin config
    configs.insert(
        "weather-plugin".to_string(),
        json!({
            "api_key": "demo-key-12345",
            "base_url": "https://api.weather.example.com"
        }),
    );

    // Database plugin config
    configs.insert(
        "database-plugin".to_string(),
        json!({
            "connection_string": "postgresql://user:pass@localhost:5432/mydb",
            "pool_size": 10
        }),
    );

    configs
}

// ==========================================
// Step 5: Error Handling for Plugin Failures
// ==========================================

/// Plugin error types
#[derive(Debug)]
pub enum PluginError {
    /// Plugin initialization failed
    InitFailed(String),
    /// Plugin execution failed
    ExecutionFailed(String),
    /// Plugin not found
    NotFound(String),
    /// Tool not found in plugin
    ToolNotFound(String),
    /// Plugin configuration error
    ConfigError(String),
}

impl std::fmt::Display for PluginError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PluginError::InitFailed(msg) => write!(f, "Plugin initialization failed: {}", msg),
            PluginError::ExecutionFailed(msg) => write!(f, "Plugin execution failed: {}", msg),
            PluginError::NotFound(name) => write!(f, "Plugin not found: {}", name),
            PluginError::ToolNotFound(tool) => write!(f, "Tool not found: {}", tool),
            PluginError::ConfigError(msg) => write!(f, "Plugin configuration error: {}", msg),
        }
    }
}

impl std::error::Error for PluginError {}

/// Safe plugin execution with error handling
#[allow(dead_code)]
async fn safe_execute_plugin(
    manager: &PluginManager,
    tool_name: &str,
    params: serde_json::Value,
) -> Result<serde_json::Value, PluginError> {
    manager
        .execute_tool(tool_name, params)
        .await
        .map_err(|e| match e {
            _ if e.contains("not registered") => PluginError::ToolNotFound(tool_name.to_string()),
            _ if e.contains("not found") => PluginError::NotFound(tool_name.to_string()),
            msg => PluginError::ExecutionFailed(msg),
        })
}

// ==========================================
// Step 6: Testing a Plugin
// ==========================================

#[tokio::main]
async fn main() {
    println!("=== Plugin Development Example ===\n");

    // Create plugin manager
    let mut manager = PluginManager::new();

    // Example 1: Load and use Weather Plugin
    println!("--- Example 1: Weather Plugin ---\n");

    let weather_plugin = Box::new(WeatherPlugin::new());
    let configs = example_plugin_configs();

    match manager.load_plugin(weather_plugin, configs.get("weather-plugin").cloned()) {
        Ok(_) => println!("Weather plugin loaded successfully\n"),
        Err(e) => println!("Failed to load weather plugin: {}\n", e),
    }

    // Export all schemas
    println!("Exported tool schemas:");
    for schema in manager.export_schemas() {
        println!(
            "  - {}",
            schema["function"]["name"].as_str().unwrap_or("unknown")
        );
    }
    println!();

    // Execute weather tool
    println!("Executing weather.current tool:");
    match manager.execute_tool("weather.current", json!({"location": "Tokyo"})).await {
        Ok(result) => println!("{}\n", serde_json::to_string_pretty(&result).unwrap()),
        Err(e) => println!("Error: {}\n", e),
    }

    // Example 2: Load and use Database Plugin
    println!("--- Example 2: Database Plugin ---\n");

    let db_plugin = Box::new(DatabasePlugin::new());

    match manager.load_plugin(db_plugin, configs.get("database-plugin").cloned()) {
        Ok(_) => println!("Database plugin loaded successfully\n"),
        Err(e) => println!("Failed to load database plugin: {}\n", e),
    }

    // Execute database tool
    println!("Executing db.query tool:");
    match manager
        .execute_tool("db.query", json!({"sql": "SELECT * FROM users LIMIT 10"}))
        .await
    {
        Ok(result) => println!("{}\n", serde_json::to_string_pretty(&result).unwrap()),
        Err(e) => println!("Error: {}\n", e),
    }

    // Example 3: Error handling
    println!("--- Example 3: Error Handling ---\n");

    println!("Attempting to call unknown tool:");
    match manager.execute_tool("unknown.tool", json!({})).await {
        Ok(_) => println!("Unexpected success\n"),
        Err(e) => println!("Caught error: {}\n", e),
    }

    // Example 4: Plugin cleanup
    println!("--- Example 4: Plugin Cleanup ---\n");
    match manager.cleanup_all() {
        Ok(_) => println!("All plugins cleaned up successfully\n"),
        Err(e) => println!("Cleanup error: {}\n", e),
    }

    // Example 5: Demonstrating extensible design
    println!("--- Example 5: Extensibility Design ---\n");
    println!("Plugin system benefits:");
    println!("  ✓ Modular architecture - plugins are independently developed");
    println!("  ✓ Version management - each plugin has its own version");
    println!("  ✓ Configurable - plugins accept custom configuration");
    println!("  ✓ Safe failure - a plugin failure doesn't crash the system");
    println!("  ✓ Easy testing - plugins can be tested in isolation");
    println!("  ✓ Future: dynamic loading with libloading for hot-reload\n");
}

// ==========================================
// Plugin System Extensibility Notes
// ==========================================
//
// Current implementation (this example):
//   - Plugins are compiled into the binary
//   - Plugin loading happens at startup
//   - No hot-reload capability
//
// Future enhancement directions:
//   1. Dynamic Loading: Use libloading crate to load .so/.dylib/.dll files
//   2. Plugin Discovery: Scan ~/.sov/plugins/ for plugin libraries
//   3. Hot Reload: Reload plugins without restarting sov-cli
//   4. Plugin Marketplace: Share and discover plugins
//   5. Security: Sandbox plugins with WASM for safe execution
//   6. IPC: Run plugins in separate processes for isolation
//
// Integration with sov-cli runtime:
//   - Plugin schemas are merged with export_schemas()
//   - Plugin tools are routed through AdvancedDispatcher
//   - Plugin errors are handled by the error recovery system
//
// This design is inspired by:
//   - VS Code extensions (manifest-based, event-driven)
//   - WordPress plugins (hooks and filters)
//   - Neovim plugins (Lua-based, hot-reloadable)

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_weather_plugin_init() {
        let mut plugin = WeatherPlugin::new();
        let config = json!({"api_key": "test-key"});

        let result = plugin.init(Some(&config));
        assert!(result.is_ok());
        assert_eq!(plugin.status, PluginStatus::Ready);
    }

    #[tokio::test]
    async fn test_weather_plugin_register_tools() {
        let plugin = WeatherPlugin::new();
        let tools = plugin.register_tools();

        assert!(tools.contains_key("weather.current"));
        assert!(tools.contains_key("weather.forecast"));
        assert_eq!(tools.len(), 2);
    }

    #[tokio::test]
    async fn test_weather_plugin_execute() {
        let plugin = WeatherPlugin::new();
        let params = json!({"location": "Tokyo"});

        let result = plugin.execute("weather.current", params).await;
        assert!(result.is_ok());

        let json = result.unwrap();
        assert_eq!(json["location"], "Tokyo");
        assert!(json["temperature"].is_string());
    }

    #[tokio::test]
    async fn test_plugin_manager_load() {
        let mut manager = PluginManager::new();
        let plugin = Box::new(WeatherPlugin::new());

        let result = manager.load_plugin(plugin, None);
        assert!(result.is_ok());
        assert_eq!(manager.plugins.len(), 1);
    }

    #[tokio::test]
    async fn test_plugin_manager_execute() {
        let mut manager = PluginManager::new();
        let plugin = Box::new(WeatherPlugin::new());

        manager.load_plugin(plugin, None).unwrap();

        let result = manager.execute_tool("weather.current", json!({"location": "London"})).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_plugin_cleanup() {
        let mut plugin = WeatherPlugin::new();
        plugin.init(None).unwrap();

        assert_eq!(plugin.status, PluginStatus::Ready);

        let result = plugin.cleanup();
        assert!(result.is_ok());
        assert_eq!(plugin.status, PluginStatus::Disabled);
    }

    #[tokio::test]
    async fn test_database_plugin_requires_config() {
        let mut plugin = DatabasePlugin::new();

        // Should fail without config
        let result = plugin.init(None);
        assert!(result.is_err());

        // Should succeed with config
        let config = json!({"connection_string": "postgresql://localhost/test"});
        let result = plugin.init(Some(&config));
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_safe_execute_error_handling() {
        let manager = PluginManager::new();

        let result = safe_execute_plugin(&manager, "unknown.tool", json!({})).await;
        assert!(matches!(result, Err(PluginError::ToolNotFound(_))));
    }

    #[tokio::test]
    async fn test_plugin_metadata() {
        let plugin = WeatherPlugin::new();
        let metadata = plugin.metadata();

        assert_eq!(metadata.name, "weather-plugin");
        assert_eq!(metadata.version, "1.0.0");
        assert_eq!(metadata.min_sov_version, "2.1.0");
    }
}

// Verified: compiles with sov-cli v2.1.0
