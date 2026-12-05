//! Custom Tool Creation Example
//!
//! This example demonstrates how to create and register custom tools with sov-cli.
//! Custom tools allow you to extend sov-cli's functionality with your own operations
//! that can be called through the unified runtime dispatcher.
//!
//! Usage:
//!   cargo run --example custom_tool

use serde_json::json;
use std::collections::HashMap;

// ==========================================
// Step 1: Define Custom Tool JSON Schema
// ==========================================
//
// Tools are defined using OpenAI-style function schemas that describe:
// - Tool name (how it's called)
// - Description (what it does)
// - Parameters (input format with types and validation)

/// Example 1: Weather API Tool Schema
///
/// This tool fetches current weather information for a given location.
/// It demonstrates a simple tool with string parameters.
fn weather_tool_schema() -> serde_json::Value {
    json!({
        "type": "function",
        "function": {
            "name": "weather.get",
            "description": "Fetches current weather information for a given location including temperature, humidity, and conditions",
            "parameters": {
                "type": "object",
                "properties": {
                    "location": {
                        "type": "string",
                        "description": "City name or location (e.g., 'Tokyo', 'New York', 'London')"
                    },
                    "units": {
                        "type": "string",
                        "enum": ["celsius", "fahrenheit"],
                        "description": "Temperature units to use (default: celsius)"
                    }
                },
                "required": ["location"]
            }
        }
    })
}

/// Example 2: File Organizer Tool Schema
///
/// This tool organizes files in a directory by their extension.
/// It demonstrates a tool with array parameters and options.
fn file_organizer_schema() -> serde_json::Value {
    json!({
        "type": "function",
        "function": {
            "name": "files.organize",
            "description": "Organizes files in a directory by grouping them into subdirectories based on file extensions",
            "parameters": {
                "type": "object",
                "properties": {
                    "directory": {
                        "type": "string",
                        "description": "Path to the directory to organize"
                    },
                    "extensions": {
                        "type": "array",
                        "items": {"type": "string"},
                        "description": "File extensions to organize (e.g., ['jpg', 'png', 'pdf']). Empty means all files."
                    },
                    "dry_run": {
                        "type": "boolean",
                        "description": "If true, only show what would be done without making changes (default: false)"
                    }
                },
                "required": ["directory"]
            }
        }
    })
}

/// Example 3: Calculator Tool Schema
///
/// This tool performs mathematical calculations.
/// It demonstrates a tool with enum parameters for operation selection.
fn calculator_schema() -> serde_json::Value {
    json!({
        "type": "function",
        "function": {
            "name": "calc.calculate",
            "description": "Performs basic mathematical calculations on two numbers",
            "parameters": {
                "type": "object",
                "properties": {
                    "operation": {
                        "type": "string",
                        "enum": ["add", "subtract", "multiply", "divide", "power"],
                        "description": "The mathematical operation to perform"
                    },
                    "a": {
                        "type": "number",
                        "description": "First number"
                    },
                    "b": {
                        "type": "number",
                        "description": "Second number"
                    }
                },
                "required": ["operation", "a", "b"]
            }
        }
    })
}

// ==========================================
// Step 2: Implement Tool Handler Functions
// ==========================================
//
// Tool handlers are async functions that take parameters and return JSON results.
// They should handle errors gracefully and return structured responses.

/// Weather tool handler - simulates fetching weather data
///
/// In a real implementation, this would call a weather API service.
/// Here we simulate the response with realistic data.
async fn handle_weather_get(params: serde_json::Value) -> Result<serde_json::Value, String> {
    let location = params
        .get("location")
        .and_then(|v| v.as_str())
        .ok_or("Missing required parameter: location")?;

    let units = params.get("units").and_then(|v| v.as_str()).unwrap_or("celsius");

    // Simulate weather data (in production, call actual weather API)
    let temp_c = match location.to_lowercase().as_str() {
        "tokyo" => 22,
        "new york" => 15,
        "london" => 12,
        "sydney" => 28,
        _ => 20,
    };

    let (temp, conditions) = match units {
        "fahrenheit" => {
            let temp_f = (temp_c * 9 / 5) + 32;
            (temp_f, "Partly Cloudy")
        }
        _ => (temp_c, "Sunny"),
    };

    Ok(json!({
        "location": location,
        "temperature": temp,
        "units": units,
        "conditions": conditions,
        "humidity": 65
    }))
}

/// File organizer handler - simulates file organization
///
/// In a real implementation, this would use std::fs to organize files.
/// Here we return a simulated organization plan.
async fn handle_file_organize(params: serde_json::Value) -> Result<serde_json::Value, String> {
    let directory = params
        .get("directory")
        .and_then(|v| v.as_str())
        .ok_or("Missing required parameter: directory")?;

    let dry_run = params.get("dry_run").and_then(|v| v.as_bool()).unwrap_or(false);

    // Simulated file organization result
    let actions = vec![
        json!({
            "file": "photo1.jpg",
            "destination": "images/",
            "action": "move"
        }),
        json!({
            "file": "document.pdf",
            "destination": "documents/",
            "action": "move"
        }),
        json!({
            "file": "script.sh",
            "destination": "scripts/",
            "action": "move"
        }),
    ];

    Ok(json!({
        "directory": directory,
        "dry_run": dry_run,
        "actions_count": actions.len(),
        "actions": actions,
        "status": if dry_run { "simulated" } else { "completed" }
    }))
}

/// Calculator handler - performs mathematical operations
async fn handle_calculator(params: serde_json::Value) -> Result<serde_json::Value, String> {
    let operation = params
        .get("operation")
        .and_then(|v| v.as_str())
        .ok_or("Missing required parameter: operation")?;

    let a = params
        .get("a")
        .and_then(|v| v.as_f64())
        .ok_or("Missing or invalid parameter: a")?;

    let b = params
        .get("b")
        .and_then(|v| v.as_f64())
        .ok_or("Missing or invalid parameter: b")?;

    let result = match operation {
        "add" => a + b,
        "subtract" => a - b,
        "multiply" => a * b,
        "divide" => {
            if b == 0.0 {
                return Err("Division by zero".to_string());
            }
            a / b
        }
        "power" => a.powf(b),
        _ => return Err(format!("Unknown operation: {}", operation)),
    };

    Ok(json!({
        "operation": operation,
        "operands": [a, b],
        "result": result
    }))
}

// ==========================================
// Step 3: Custom Tool Registry
// ==========================================
//
// A simple registry to map tool names to their handlers and schemas.
// In production, you would integrate this with the runtime dispatcher.

#[allow(dead_code)]
struct CustomTool {
    name: String,
    schema: serde_json::Value,
    handler: fn(serde_json::Value) -> futures::future::BoxFuture<'static, Result<serde_json::Value, String>>,
}

impl CustomTool {
    fn new(
        name: &str,
        schema: serde_json::Value,
        handler: fn(serde_json::Value) -> futures::future::BoxFuture<'static, Result<serde_json::Value, String>>,
    ) -> Self {
        Self {
            name: name.to_string(),
            schema,
            handler,
        }
    }

    fn execute(&self, params: serde_json::Value) -> futures::future::BoxFuture<'static, Result<serde_json::Value, String>> {
        (self.handler)(params)
    }
}

/// Create a registry of all custom tools
fn create_tool_registry() -> HashMap<String, CustomTool> {
    let mut registry = HashMap::new();

    registry.insert(
        "weather.get".to_string(),
        CustomTool::new(
            "weather.get",
            weather_tool_schema(),
            |params| Box::pin(handle_weather_get(params)),
        ),
    );

    registry.insert(
        "files.organize".to_string(),
        CustomTool::new(
            "files.organize",
            file_organizer_schema(),
            |params| Box::pin(handle_file_organize(params)),
        ),
    );

    registry.insert(
        "calc.calculate".to_string(),
        CustomTool::new(
            "calc.calculate",
            calculator_schema(),
            |params| Box::pin(handle_calculator(params)),
        ),
    );

    registry
}

// ==========================================
// Step 4: Using Custom Tools in a Session
// ==========================================

#[tokio::main]
async fn main() {
    println!("=== Custom Tool Creation Example ===\n");

    // Create the tool registry
    let registry = create_tool_registry();

    // Example 1: Using the Weather Tool
    println!("--- Example 1: Weather Tool ---");
    if let Some(tool) = registry.get("weather.get") {
        println!("Tool Schema:");
        println!("{}", serde_json::to_string_pretty(&tool.schema).unwrap());

        println!("\nExecuting tool with location='Tokyo', units='celsius':");
        let params = json!({"location": "Tokyo", "units": "celsius"});
        match tool.execute(params).await {
            Ok(result) => println!("Result: {}\n", serde_json::to_string_pretty(&result).unwrap()),
            Err(e) => println!("Error: {}\n", e),
        }
    }

    // Example 2: Using the File Organizer Tool
    println!("--- Example 2: File Organizer Tool ---");
    if let Some(tool) = registry.get("files.organize") {
        println!("Tool Schema:");
        println!("{}", serde_json::to_string_pretty(&tool.schema).unwrap());

        println!("\nExecuting tool with directory='/home/user/docs', dry_run=true:");
        let params = json!({"directory": "/home/user/docs", "dry_run": true});
        match tool.execute(params).await {
            Ok(result) => println!("Result: {}\n", serde_json::to_string_pretty(&result).unwrap()),
            Err(e) => println!("Error: {}\n", e),
        }
    }

    // Example 3: Using the Calculator Tool
    println!("--- Example 3: Calculator Tool ---");
    if let Some(tool) = registry.get("calc.calculate") {
        println!("Tool Schema:");
        println!("{}", serde_json::to_string_pretty(&tool.schema).unwrap());

        println!("\nExecuting tool with operation='add', a=10, b=5:");
        let params = json!({"operation": "add", "a": 10, "b": 5});
        match tool.execute(params).await {
            Ok(result) => println!("Result: {}\n", serde_json::to_string_pretty(&result).unwrap()),
            Err(e) => println!("Error: {}\n", e),
        }

        println!("Executing tool with operation='divide', a=100, b=4:");
        let params = json!({"operation": "divide", "a": 100, "b": 4});
        match tool.execute(params).await {
            Ok(result) => println!("Result: {}\n", serde_json::to_string_pretty(&result).unwrap()),
            Err(e) => println!("Error: {}\n", e),
        }
    }

    // Example 4: Error Handling
    println!("--- Example 4: Error Handling ---");
    if let Some(tool) = registry.get("calc.calculate") {
        println!("Executing tool with division by zero:");
        let params = json!({"operation": "divide", "a": 10, "b": 0});
        match tool.execute(params).await {
            Ok(result) => println!("Result: {}\n", serde_json::to_string_pretty(&result).unwrap()),
            Err(e) => println!("Error: {}\n", e),
        }

        println!("Executing tool with missing required parameter:");
        let params = json!({"operation": "add", "a": 10}); // missing 'b'
        match tool.execute(params).await {
            Ok(result) => println!("Result: {}\n", serde_json::to_string_pretty(&result).unwrap()),
            Err(e) => println!("Error: {}\n", e),
        }
    }

    // Example 5: Exporting All Tool Schemas
    println!("--- Example 5: Export All Tool Schemas ---");
    println!("Total tools registered: {}", registry.len());
    println!("\nAll tool schemas:");
    for (name, tool) in &registry {
        println!("\n[{}]", name);
        println!("{}", serde_json::to_string_pretty(&tool.schema).unwrap());
    }
}

// ==========================================
// Step 5: Testing Custom Tools
// ==========================================
//
// The following section demonstrates how to write tests for custom tools.
// Tests verify that tools handle valid inputs, edge cases, and errors correctly.

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[tokio::test]
    async fn test_weather_tool_valid_input() {
        let params = json!({"location": "Tokyo", "units": "celsius"});
        let result = handle_weather_get(params).await;

        assert!(result.is_ok());
        let json = result.unwrap();
        assert_eq!(json["location"], "Tokyo");
        assert_eq!(json["units"], "celsius");
        assert!(json["temperature"].is_number());
    }

    #[tokio::test]
    async fn test_weather_tool_missing_location() {
        let params = json!({"units": "celsius"}); // missing location
        let result = handle_weather_get(params).await;

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Missing required parameter"));
    }

    #[tokio::test]
    async fn test_calculator_add() {
        let params = json!({"operation": "add", "a": 10, "b": 5});
        let result = handle_calculator(params).await;

        assert!(result.is_ok());
        let json = result.unwrap();
        assert_eq!(json["operation"], "add");
        assert_eq!(json["result"], 15.0);
    }

    #[tokio::test]
    async fn test_calculator_division_by_zero() {
        let params = json!({"operation": "divide", "a": 10, "b": 0});
        let result = handle_calculator(params).await;

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Division by zero");
    }

    #[tokio::test]
    async fn test_calculator_unknown_operation() {
        let params = json!({"operation": "modulo", "a": 10, "b": 3});
        let result = handle_calculator(params).await;

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Unknown operation"));
    }

    #[tokio::test]
    async fn test_file_organizer_dry_run() {
        let params = json!({"directory": "/tmp/test", "dry_run": true});
        let result = handle_file_organize(params).await;

        assert!(result.is_ok());
        let json = result.unwrap();
        assert_eq!(json["directory"], "/tmp/test");
        assert_eq!(json["dry_run"], true);
        assert_eq!(json["status"], "simulated");
        assert!(json["actions"].is_array());
    }

    #[tokio::test]
    async fn test_file_organizer_missing_directory() {
        let params = json!({"dry_run": true}); // missing directory
        let result = handle_file_organize(params).await;

        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Missing required parameter"));
    }

    #[tokio::test]
    async fn test_tool_registry_contains_all_tools() {
        let registry = create_tool_registry();

        assert!(registry.contains_key("weather.get"));
        assert!(registry.contains_key("files.organize"));
        assert!(registry.contains_key("calc.calculate"));
        assert_eq!(registry.len(), 3);
    }

    #[tokio::test]
    async fn test_tool_schemas_are_valid_json() {
        let schemas = vec![
            weather_tool_schema(),
            file_organizer_schema(),
            calculator_schema(),
        ];

        for schema in schemas {
            // Verify schema is valid JSON
            let serialized = serde_json::to_string(&schema).unwrap();
            let _parsed: serde_json::Value = serde_json::from_str(&serialized).unwrap();

            // Verify schema structure
            assert_eq!(schema["type"], "function");
            assert!(schema["function"].is_object());
            assert!(schema["function"]["name"].is_string());
            assert!(schema["function"]["description"].is_string());
            assert!(schema["function"]["parameters"].is_object());
        }
    }
}

// Verified: compiles with sov-cli v2.1.0
