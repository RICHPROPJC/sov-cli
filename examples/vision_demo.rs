//! Vision Demo Example
//!
//! This example demonstrates how to use sov-cli vision commands
//! for image analysis, OCR, and agent-based multimodal tasks.
//!
//! Usage:
//!   cargo run --example vision_demo

use std::path::Path;
use std::process::Command;

fn main() {
    // Example 1: Basic image analysis (see mode)
    println!("=== Example 1: Basic image analysis (see mode) ===");
    let test_image = get_test_image_path();
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "vision",
            "see",
            &test_image,
            "--prompt",
            "Describe this image in detail",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli vision see");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    if !stdout.is_empty() {
        println!("Output:\n{}\n", stdout);
    }
    if !stderr.is_empty() {
        println!("Errors:\n{}\n", stderr);
    }

    // Example 2: OCR mode for text extraction
    println!("=== Example 2: OCR mode (text extraction) ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "vision",
            "ocr",
            &test_image,
            "--output",
            "json",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli vision ocr");

    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&stdout) {
            println!("OCR Results:");
            if let Some(text) = json.get("text").and_then(|t| t.as_str()) {
                println!("  Extracted text: {}", text);
            }
            if let Some(confidence) = json.get("confidence") {
                println!("  Confidence: {}", confidence);
            }
        }
    } else {
        println!("OCR failed - image may not contain text");
    }
    println!();

    // Example 3: Agent mode for multimodal reasoning
    println!("=== Example 3: Agent mode (multimodal reasoning) ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "vision",
            "agent",
            &test_image,
            "--prompt",
            "Analyze this image and answer: What is the main subject?",
            "--provider",
            "openai",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli vision agent");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    if !stdout.is_empty() {
        println!("Agent response:\n{}\n", stdout);
    }

    // Example 4: Batch processing multiple images
    println!("=== Example 4: Batch processing multiple images ===");
    let images = [
        get_test_image_path(),
        get_test_image_path(), // Using same image twice for demo
    ];

    for (i, image) in images.iter().enumerate() {
        let output = Command::new("cargo")
            .args([
                "run",
                "--",
                "vision",
                "see",
                image,
                "--prompt",
                "Quick description",
                "--quiet",
            ])
            .current_dir("..")
            .output()
            .expect("Failed to execute sov-cli vision see");

        if output.status.success() {
            println!("✓ Image {}: Analysis complete", i + 1);
        } else {
            println!("✗ Image {}: Analysis failed", i + 1);
        }
    }
    println!();

    // Example 5: Vision with custom model
    println!("=== Example 5: Vision with custom model ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "vision",
            "see",
            &test_image,
            "--model",
            "gpt-4o",
            "--prompt",
            "What colors are present in this image?",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli vision see");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    if !stdout.is_empty() {
        println!("Model output:\n{}\n", stdout);
    }

    // Example 6: Auto-detect mode
    println!("=== Example 6: Auto-detect mode ===");
    let output = Command::new("cargo")
        .args([
            "run",
            "--",
            "vision",
            "see",
            &test_image,
            "--auto",
            "--prompt",
            "Analyze this content",
        ])
        .current_dir("..")
        .output()
        .expect("Failed to execute sov-cli vision see");

    let stdout = String::from_utf8_lossy(&output.stdout);
    println!(
        "Status: {}",
        if output.status.success() {
            "SUCCESS"
        } else {
            "FAILED"
        }
    );
    if !stdout.is_empty() {
        println!("Auto-detect output:\n{}\n", stdout);
    }
}

/// Get a test image path for demonstration
/// In production, this would point to a real image file
fn get_test_image_path() -> String {
    // For demo purposes, return a placeholder path
    // In real usage, this would be an actual image file
    if Path::new("/tmp/test_image.png").exists() {
        "/tmp/test_image.png".to_string()
    } else {
        // Create a dummy path for demonstration
        // The actual command will fail but the example shows usage
        "/tmp/demo_image.png".to_string()
    }
}

// Verified: compiles with sov-cli v2.1.0
