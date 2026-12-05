//! System automation and screenshot tools.
//!
//! This module provides desktop automation capabilities including mouse/keyboard control
//! and screenshot capture. Requires the "desktop" feature flag.

use anyhow::Result;
use serde_json::Value;

#[cfg(feature = "desktop")]
use crate::error::SovaError;

#[cfg(feature = "desktop")]
use enigo::{Button, Coordinate, Direction, Enigo, Keyboard, Mouse, Settings};

#[cfg(feature = "desktop")]
use screenshots::Screen;

#[cfg(feature = "desktop")]
use base64::{engine::general_purpose::STANDARD, Engine as _};

/// Execute a desktop automation action.
///
/// This function performs various desktop automation tasks including mouse movement,
/// clicking, and text typing. Requires the "desktop" feature flag.
///
/// # Arguments
///
/// * `_action` - The action to perform: "mouse_move", "click", "left_click", "right_click", or "type"
/// * `_x` - Optional X coordinate for mouse actions
/// * `_y` - Optional Y coordinate for mouse actions
/// * `_text` - Optional text string for the "type" action
///
/// # Returns
///
/// A JSON value containing the operation status and message
pub async fn run_sys_act(
    _action: &str,
    _x: Option<i32>,
    _y: Option<i32>,
    _text: Option<&str>,
) -> Result<Value> {
    #[cfg(feature = "desktop")]
    {
        let action = _action;
        let x = _x;
        let y = _y;
        let text = _text;
        let mut enigo = Enigo::new(&Settings::default()).map_err(|e| SovaError::ToolError {
            tool: "sys".to_string(),
            message: format!("Failed to init Enigo: {:?}", e),
        })?;

        match action {
            "mouse_move" => {
                if let (Some(x), Some(y)) = (x, y) {
                    enigo
                        .move_mouse(x, y, Coordinate::Abs)
                        .map_err(|e| SovaError::ToolError {
                            tool: "sys".to_string(),
                            message: format!("Failed to move mouse: {:?}", e),
                        })?;
                }
            }
            "click" | "left_click" => {
                if let (Some(x), Some(y)) = (x, y) {
                    enigo
                        .move_mouse(x, y, Coordinate::Abs)
                        .map_err(|e| SovaError::ToolError {
                            tool: "sys".to_string(),
                            message: format!("Failed to move mouse: {:?}", e),
                        })?;
                }
                enigo
                    .button(Button::Left, Direction::Click)
                    .map_err(|e| SovaError::ToolError {
                        tool: "sys".to_string(),
                        message: format!("Failed to click: {:?}", e),
                    })?;
            }
            "right_click" => {
                if let (Some(x), Some(y)) = (x, y) {
                    enigo
                        .move_mouse(x, y, Coordinate::Abs)
                        .map_err(|e| SovaError::ToolError {
                            tool: "sys".to_string(),
                            message: format!("Failed to move mouse: {:?}", e),
                        })?;
                }
                enigo.button(Button::Right, Direction::Click).map_err(|e| {
                    SovaError::ToolError {
                        tool: "sys".to_string(),
                        message: format!("Failed to click: {:?}", e),
                    }
                })?;
            }
            "type" => {
                if let Some(txt) = text {
                    enigo.text(txt).map_err(|e| SovaError::ToolError {
                        tool: "sys".to_string(),
                        message: format!("Failed to type text: {:?}", e),
                    })?;
                }
            }
            _ => {
                return Err(SovaError::ToolError {
                    tool: "sys".to_string(),
                    message: format!("Unknown action: {}", action),
                }
                .into())
            }
        }

        Ok(serde_json::json!({
            "status": "success",
            "message": format!("Executed OS action: {}", action)
        }))
    }

    #[cfg(not(feature = "desktop"))]
    {
        Ok(serde_json::json!({
            "status": "error",
            "message": "Desktop automation not available. Rebuild with --features desktop"
        }))
    }
}

/// Capture a screenshot of the primary display.
///
/// This function takes a screenshot of the primary monitor and returns it
/// as a base64-encoded PNG image. Requires the "desktop" feature flag.
///
/// # Returns
///
/// A JSON value containing:
/// - `status`: "success" or "error"
/// - `image_base64`: The base64-encoded image data (on success)
/// - `image_base64_prefix`: The data URI prefix for the image
/// - `format`: The image format ("png")
/// - `width`: Screen width in pixels (on success)
/// - `height`: Screen height in pixels (on success)
/// - `message`: Error message if desktop feature is not enabled
pub async fn run_sys_snapshot(output_file: Option<&str>) -> Result<Value> {
    #[cfg(feature = "desktop")]
    {
        let screens =
            Screen::all().map_err(|e| SovaError::NetworkError(format!("Screen err: {:?}", e)))?;
        let primary = screens
            .first()
            .ok_or_else(|| SovaError::NetworkError("No active display found".to_string()))?;

        let image = primary
            .capture()
            .map_err(|e| SovaError::NetworkError(format!("Capture err: {:?}", e)))?;

        let mut cursor = std::io::Cursor::new(Vec::new());
        image
            .write_to(&mut cursor, image::ImageOutputFormat::Png)
            .map_err(|e| SovaError::NetworkError(format!("PNG encoding err: {:?}", e)))?;
        let buffer = cursor.into_inner();

        // If output_file is specified, save directly to file
        if let Some(path) = output_file {
            std::fs::write(path, &buffer).map_err(|e| SovaError::NetworkError(format!("Failed to write file: {:?}", e)))?;
            return Ok(serde_json::json!({
                "status": "success",
                "path": path,
                "format": "png",
                "width": primary.display_info.width,
                "height": primary.display_info.height,
                "size_bytes": buffer.len()
            }));
        }

        // Otherwise return base64
        let b64 = STANDARD.encode(&buffer);

        Ok(serde_json::json!({
            "status": "success",
            "image_base64_prefix": "data:image/png;base64,",
            "image_base64": b64,
            "format": "png",
            "width": primary.display_info.width,
            "height": primary.display_info.height
        }))
    }

    #[cfg(not(feature = "desktop"))]
    {
        Ok(serde_json::json!({
            "status": "error",
            "message": "Screenshot not available. Rebuild with --features desktop"
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_sys_act_no_desktop_feature() {
        let result = run_sys_act("click", Some(100), Some(200), None).await;
        assert!(result.is_ok());
        let json = result.unwrap();
        assert_eq!(json["status"], "error");
        let msg = json["message"].as_str().unwrap();
        assert!(msg.contains("desktop") || msg.contains("Desktop"));
    }

    #[tokio::test]
    async fn test_sys_snapshot_no_desktop_feature() {
        let result = run_sys_snapshot().await;
        assert!(result.is_ok());
        let json = result.unwrap();
        assert_eq!(json["status"], "error");
        let msg = json["message"].as_str().unwrap();
        assert!(msg.contains("desktop") || msg.contains("Desktop"));
    }

    #[tokio::test]
    async fn test_sys_act_unknown_action() {
        let result = run_sys_act("fly", None, None, None).await;
        assert!(result.is_ok());
        let json = result.unwrap();

        #[cfg(feature = "desktop")]
        {
            assert_eq!(json["status"], "error");
            let msg = json["message"].as_str().unwrap();
            assert!(msg.contains("Unknown") || msg.contains("unknown"));
        }

        #[cfg(not(feature = "desktop"))]
        {
            assert_eq!(json["status"], "error");
            let msg = json["message"].as_str().unwrap();
            assert!(msg.contains("desktop") || msg.contains("Desktop"));
        }
    }

    #[tokio::test]
    async fn test_sys_act_valid_json_action() {
        let result = run_sys_act("mouse_move", Some(100), Some(200), None).await;
        assert!(result.is_ok());
        let json = result.unwrap();

        #[cfg(feature = "desktop")]
        {
            assert_eq!(json["status"], "success");
            let msg = json["message"].as_str().unwrap();
            assert!(msg.contains("mouse_move") || msg.contains("OS action"));
        }

        #[cfg(not(feature = "desktop"))]
        {
            assert_eq!(json["status"], "error");
            assert!(json["message"].as_str().unwrap().contains("desktop"));
        }
    }

    #[tokio::test]
    async fn test_sys_snapshot_returns_base64() {
        let result = run_sys_snapshot().await;
        assert!(result.is_ok());
        let json = result.unwrap();

        #[cfg(feature = "desktop")]
        {
            assert_eq!(json["status"], "success");
            assert!(json.get("image_base64").is_some());
            assert!(json.get("format").is_some());
            assert_eq!(json["format"], "png");
        }

        #[cfg(not(feature = "desktop"))]
        {
            assert_eq!(json["status"], "error");
            assert!(json["message"].as_str().unwrap().contains("desktop"));
        }
    }

    #[tokio::test]
    async fn test_sys_act_click_action_with_coordinates() {
        let result = run_sys_act("click", Some(300), Some(400), None).await;
        assert!(result.is_ok());
        let json = result.unwrap();

        #[cfg(feature = "desktop")]
        {
            assert_eq!(json["status"], "success");
            let msg = json["message"].as_str().unwrap();
            assert!(msg.contains("click"));
        }

        #[cfg(not(feature = "desktop"))]
        {
            assert_eq!(json["status"], "error");
        }
    }

    #[tokio::test]
    async fn test_sys_act_type_action_with_text() {
        let test_text = Some("Hello World");
        let result = run_sys_act("type", None, None, test_text).await;
        assert!(result.is_ok());
        let json = result.unwrap();

        #[cfg(feature = "desktop")]
        {
            assert_eq!(json["status"], "success");
            let msg = json["message"].as_str().unwrap();
            assert!(msg.contains("type") || msg.contains("OS action"));
        }

        #[cfg(not(feature = "desktop"))]
        {
            assert_eq!(json["status"], "error");
        }
    }
}
