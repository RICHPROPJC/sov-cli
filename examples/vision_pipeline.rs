//! Vision Pipeline Example
//!
//! This example demonstrates a comprehensive vision processing pipeline using
//! sov-cli's vision capabilities. It shows how to:
//!
//! 1. Load images from files and URLs
//! 2. Use all three vision backends (see, ocr, agent)
//! 3. Batch process multiple images
//! 4. Handle vision errors gracefully
//! 5. Compare outputs from different backends
//!
//! Usage:
//!   cargo run --example vision_pipeline
//!
//! Prerequisites:
//!   - Vision services running on ports 8083 (see), 8086 (ocr), 8088 (agent)
//!   - Or update the port configuration in your ~/.sov-cli.toml

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

/// Result from processing an image with a specific backend
#[derive(Debug)]
struct VisionResult {
    backend: String,
    image_path: String,
    success: bool,
    duration_ms: u128,
    output: String,
    error: Option<String>,
}

/// Comparison of different backends for the same image
#[derive(Debug)]
struct BackendComparison {
    image_path: String,
    results: HashMap<String, VisionResult>,
}

fn main() {
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║         Vision Pipeline Example - sov-cli v2.1.0          ║");
    println!("╚════════════════════════════════════════════════════════════╝\n");

    // Step 1: Setup test images
    println!("Step 1: Setting up test images...");
    let test_images = setup_test_images();
    println!("  ✓ Configured {} test image(s)\n", test_images.len());

    // Step 2: Test loading images from different sources
    println!("Step 2: Testing image loading from different sources...");
    demonstrate_image_loading();
    println!();

    // Step 3: Test each vision backend individually
    println!("Step 3: Testing individual vision backends...\n");

    for image in &test_images {
        println!("  Testing image: {}", image);

        // Test 'see' backend (general image analysis)
        if let Some(result) = test_backend("see", image, "Describe this image briefly.") {
            print_result_summary(&result);
        }

        // Test 'ocr' backend (text extraction)
        if let Some(result) = test_backend("ocr", image, "") {
            print_result_summary(&result);
        }

        // Test 'agent' backend (multimodal reasoning)
        if let Some(result) = test_backend("agent", image, "What is the main subject of this image?") {
            print_result_summary(&result);
        }

        println!();
    }

    // Step 4: Batch processing multiple images
    println!("Step 4: Batch processing multiple images...");
    demonstrate_batch_processing(&test_images);
    println!();

    // Step 5: Compare backends on the same image
    println!("Step 5: Comparing outputs from different backends...");
    if let Some(first_image) = test_images.first() {
        let comparison = compare_backends(first_image);
        print_comparison(&comparison);
    }
    println!();

    // Step 6: Demonstrate error handling
    println!("Step 6: Demonstrating graceful error handling...");
    demonstrate_error_handling();
    println!();

    // Step 7: Performance summary
    println!("Step 7: Performance Summary");
    println!("  Vision pipeline testing complete!");
    println!("  Tips:");
    println!("    • 'see' is best for general image description");
    println!("    • 'ocr' excels at text extraction from images");
    println!("    • 'agent' provides detailed multimodal reasoning");
    println!("    • Use batch processing for multiple images");
    println!("    • Always handle errors when working with vision APIs");
}

/// Setup test images for demonstration
fn setup_test_images() -> Vec<String> {
    let mut images = Vec::new();

    // Try to find common test images
    let possible_paths = vec![
        "/tmp/test_image.png",
        "/tmp/demo.png",
        "/tmp/screenshot.png",
        // Add more paths as needed
    ];

    for path in possible_paths {
        if Path::new(path).exists() {
            images.push(path.to_string());
        }
    }

    // If no images found, add placeholder paths
    // (These will fail gracefully in the actual processing)
    if images.is_empty() {
        images.push("/tmp/test_vision.png".to_string());
        images.push("https://example.com/test.png".to_string());
    }

    images
}

/// Demonstrate loading images from different sources
fn demonstrate_image_loading() {
    println!("  Example sources:");

    let sources = vec![
        ("Local file path", "/path/to/image.png"),
        ("Network URL", "https://example.com/image.jpg"),
        ("Relative path", "./images/photo.png"),
    ];

    for (desc, path) in sources {
        println!("    • {}: '{}'", desc, path);
    }

    println!("  Note: The vision module automatically detects:");
    println!("    - URLs starting with http:// or https:// are passed directly");
    println!("    - Other paths are treated as local files and base64-encoded");
}

/// Test a specific vision backend with an image
fn test_backend(backend: &str, image: &str, prompt: &str) -> Option<VisionResult> {
    let start = Instant::now();

    let args = if prompt.is_empty() {
        vec!["run", "--", "vision", backend, image]
    } else {
        vec!["run", "--", "vision", backend, image, "--prompt", prompt]
    };

    let output = Command::new("cargo")
        .args(&args)
        .current_dir("..")
        .output();

    let duration = start.elapsed().as_millis();

    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();

            if output.status.success() {
                Some(VisionResult {
                    backend: backend.to_string(),
                    image_path: image.to_string(),
                    success: true,
                    duration_ms: duration,
                    output: stdout,
                    error: None,
                })
            } else {
                Some(VisionResult {
                    backend: backend.to_string(),
                    image_path: image.to_string(),
                    success: false,
                    duration_ms: duration,
                    output: String::new(),
                    error: Some(if stderr.is_empty() {
                        format!("Exit code: {:?}", output.status.code())
                    } else {
                        stderr
                    }),
                })
            }
        }
        Err(e) => Some(VisionResult {
            backend: backend.to_string(),
            image_path: image.to_string(),
            success: false,
            duration_ms: duration,
            output: String::new(),
            error: Some(format!("Failed to execute: {}", e)),
        }),
    }
}

/// Print a summary of a vision result
fn print_result_summary(result: &VisionResult) {
    let status = if result.success {
        "✓ SUCCESS"
    } else {
        "✗ FAILED"
    };

    println!("    [{}] {}: {}ms (image: {})", result.backend, status, result.duration_ms, result.image_path);

    if result.success {
        // Print first line of output for preview
        let preview = result
            .output
            .lines()
            .next()
            .unwrap_or("(no output)")
            .chars()
            .take(60)
            .collect::<String>();
        println!("      Output: {}{}", preview, if preview.len() >= 60 { "..." } else { "" });
    } else if let Some(error) = &result.error {
        let error_preview = error.chars().take(60).collect::<String>();
        println!("      Error: {}{}", error_preview, if error_preview.len() >= 60 { "..." } else { "" });
    }
}

/// Demonstrate batch processing multiple images
fn demonstrate_batch_processing(images: &[String]) {
    println!("  Processing {} images with 'see' backend...", images.len());

    let mut success_count = 0;
    let mut total_duration = 0;

    for (i, image) in images.iter().enumerate() {
        print!("    [{}/{}] ", i + 1, images.len());

        if let Some(result) = test_backend("see", image, "Quick analysis") {
            if result.success {
                success_count += 1;
                println!("✓ {}ms", result.duration_ms);
            } else {
                println!("✗ Failed: {}", result.error.unwrap_or_default());
            }
            total_duration += result.duration_ms;
        }
    }

    println!("  Batch complete: {}/{} successful", success_count, images.len());
    if success_count > 0 {
        println!("  Average time: {}ms", total_duration / success_count as u128);
    }
}

/// Compare outputs from different backends on the same image
fn compare_backends(image: &str) -> BackendComparison {
    println!("  Comparing backends on: {}", image);

    let mut results = HashMap::new();

    let prompts = HashMap::from([
        ("see", "Describe the visual content of this image."),
        ("ocr", "Extract all text visible in this image."),
        ("agent", "Analyze this image and provide a detailed assessment."),
    ]);

    for (backend, prompt) in prompts {
        if let Some(result) = test_backend(backend, image, prompt) {
            println!("    [{}] {}", backend, if result.success { "✓" } else { "✗" });
            results.insert(backend.to_string(), result);
        }
    }

    BackendComparison {
        image_path: image.to_string(),
        results,
    }
}

/// Print backend comparison results
fn print_comparison(comparison: &BackendComparison) {
    println!("\n  Comparison Results for: {}", comparison.image_path);

    for (backend, result) in &comparison.results {
        println!("\n  ┌─ {} Backend ─────────────────────────────", backend);
        println!("  │ Status: {}", if result.success { "✓ Success" } else { "✗ Failed" });
        println!("  │ Duration: {}ms", result.duration_ms);

        if result.success {
            let lines: Vec<&str> = result.output.lines().collect();
            let preview = lines.first().unwrap_or(&"(no output)");

            println!(
                "  │ Output Preview: {}{}",
                preview.chars().take(70).collect::<String>(),
                if preview.len() >= 70 { "..." } else { "" }
            );
        } else if let Some(error) = &result.error {
            println!("  │ Error: {}", error.chars().take(70).collect::<String>());
        }

        println!("  └────────────────────────────────────────────");
    }
}

/// Demonstrate error handling for various failure scenarios
fn demonstrate_error_handling() {
    println!("  Testing error scenarios:");

    let scenarios = vec![
        ("Nonexistent file", "see", "/tmp/nonexistent_image_xyz123.png"),
        ("Invalid backend", "invalid_backend", "/tmp/test.png"),
        ("Empty image path", "see", ""),
    ];

    for (desc, backend, image) in scenarios {
        print!("    • {}... ", desc);

        let result = test_backend(backend, image, "test");

        if let Some(r) = result {
            if !r.success {
                println!("✓ Handled gracefully");
                if let Some(error) = r.error {
                    let error_short = error.chars().take(50).collect::<String>();
                    println!("      Error: {}", error_short);
                }
            } else {
                println!("? Unexpected success");
            }
        } else {
            println!("✓ No result (graceful skip)");
        }
    }

    println!("\n  Key takeaways:");
    println!("    • Always check result.success before using output");
    println!("    • Use result.error for debugging and logging");
    println!("    • Invalid backends return specific error messages");
    println!("    • Missing files are caught before API calls");
}

// Verified: compiles with sov-cli v2.1.0
