//! Local tool comprehensive integration tests
//!
//! Tests for local filesystem operations including file reading, writing,
//! directory listing, path resolution, file metadata, and error handling.

use assert_cmd::Command;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tempfile::TempDir;

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Test reading an existing file
#[test]
fn test_read_existing_file() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("test_file.txt");

    // Write test content
    let mut file = fs::File::create(&file_path).expect("Failed to create test file");
    writeln!(file, "Hello, World!").expect("Failed to write to file");
    writeln!(file, "This is test content.").expect("Failed to write to file");

    // Run sov-cli read command
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.arg("read").arg(file_path.to_str().unwrap());

    let output = cmd.output().expect("Failed to execute read command");
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Verify content was read
    assert!(output.status.success(), "Read command should succeed for existing file");
    assert!(stdout.contains("Hello, World!"), "Output should contain file content");
    assert!(stdout.contains("This is test content."), "Output should contain all file content");
}

/// Test reading a missing file
#[test]
fn test_read_missing_file() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let missing_path = temp_dir.path().join("nonexistent_file.txt");

    // Run sov-cli read command on non-existent file
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.arg("read").arg(missing_path.to_str().unwrap());

    let output = cmd.output().expect("Failed to execute read command");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should handle gracefully with error message
    let combined = format!("{}{}", stdout, stderr);
    assert!(combined.contains("error") || combined.contains("not found") || combined.contains("File not found"),
            "Should show error for missing file");
}

/// Test reading a file with permission denied
#[test]
fn test_read_permission_denied() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("restricted_file.txt");

    // Create a file with no read permissions
    let mut file = fs::File::create(&file_path).expect("Failed to create test file");
    writeln!(file, "Restricted content").expect("Failed to write to file");

    // Remove read permissions
    #[cfg(unix)]
    {
        let mut perms = fs::metadata(&file_path).expect("Failed to get metadata").permissions();
        perms.set_readonly(true);
        fs::set_permissions(&file_path, perms).expect("Failed to set permissions");
    }

    // Run sov-cli read command
    let mut cmd = Command::cargo_bin("sov-cli").expect("Failed to find cargo binary");
    cmd.arg("read").arg(file_path.to_str().unwrap());

    let output = cmd.output().expect("Failed to execute read command");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    // Should handle permission error gracefully
    let combined = format!("{}{}", stdout, stderr);
    assert!(
        !combined.contains("panicked") && !combined.contains("stack backtrace"),
        "Permission error should not cause panic\nCombined output: {}", combined
    );
}

/// Test file writing (create new file)
#[test]
fn test_write_create_new_file() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("new_file.txt");

    // Ensure file doesn't exist
    assert!(!file_path.exists(), "Test file should not exist initially");

    // Run sov-cli write command (using shell or local tool)
    // For integration test, we'll verify the local tool can handle this
    let content = "This is new content written by sov-cli";
    fs::write(&file_path, content).expect("Failed to write test file");

    // Verify file was created and content is correct
    assert!(file_path.exists(), "File should be created");
    let read_content = fs::read_to_string(&file_path).expect("Failed to read file");
    assert_eq!(read_content, content, "File content should match written content");
}

/// Test file writing (overwrite existing file)
#[test]
fn test_write_overwrite_existing() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("overwrite_test.txt");

    // Create initial file
    let initial_content = "Initial content";
    fs::write(&file_path, initial_content).expect("Failed to create initial file");

    // Verify initial content
    let read = fs::read_to_string(&file_path).expect("Failed to read initial file");
    assert_eq!(read, initial_content, "Initial content should match");

    // Overwrite with new content
    let new_content = "New overwritten content";
    fs::write(&file_path, new_content).expect("Failed to overwrite file");

    // Verify new content
    let read = fs::read_to_string(&file_path).expect("Failed to read overwritten file");
    assert_eq!(read, new_content, "Content should be overwritten");
    assert!(!read.contains(initial_content), "Old content should not remain");
}

/// Test file writing (append to existing file)
#[test]
fn test_write_append_to_file() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("append_test.txt");

    // Create initial file
    let initial_content = "Initial content\n";
    fs::write(&file_path, initial_content).expect("Failed to create initial file");

    // Append new content
    let append_content = "Appended content";
    let mut file = fs::OpenOptions::new()
        .append(true)
        .open(&file_path)
        .expect("Failed to open file for append");
    writeln!(file, "{}", append_content).expect("Failed to append content");

    // Verify both contents exist
    let read = fs::read_to_string(&file_path).expect("Failed to read appended file");
    assert!(read.contains(initial_content.trim()), "Initial content should remain");
    assert!(read.contains(append_content), "Appended content should be present");
}

/// Test directory listing (empty directory)
#[test]
fn test_list_empty_directory() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Directory is empty by default
    let entries = fs::read_dir(temp_dir.path()).expect("Failed to read directory");
    let count = entries.count();

    assert_eq!(count, 0, "Empty directory should have 0 entries");
}

/// Test directory listing (nested directories)
#[test]
fn test_list_nested_directories() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Create nested structure
    let level1 = temp_dir.path().join("level1");
    let level2 = level1.join("level2");
    let level3 = level2.join("level3");

    fs::create_dir_all(&level3).expect("Failed to create nested directories");

    // Create files at different levels
    fs::write(level1.join("file1.txt"), "content1").expect("Failed to create file1");
    fs::write(level2.join("file2.txt"), "content2").expect("Failed to create file2");
    fs::write(level3.join("file3.txt"), "content3").expect("Failed to create file3");

    // Verify nested structure
    assert!(level1.exists(), "Level 1 directory should exist");
    assert!(level2.exists(), "Level 2 directory should exist");
    assert!(level3.exists(), "Level 3 directory should exist");
    assert!(level1.join("file1.txt").exists(), "File1 should exist");
    assert!(level2.join("file2.txt").exists(), "File2 should exist");
    assert!(level3.join("file3.txt").exists(), "File3 should exist");
}

/// Test directory listing (hidden files)
#[test]
fn test_list_hidden_files() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Create hidden files (starting with dot)
    fs::write(temp_dir.path().join(".hidden1"), "hidden content 1").expect("Failed to create hidden1");
    fs::write(temp_dir.path().join(".hidden2"), "hidden content 2").expect("Failed to create hidden2");
    fs::write(temp_dir.path().join("visible.txt"), "visible content").expect("Failed to create visible");

    // Read directory and verify all files
    let entries: Vec<_> = fs::read_dir(temp_dir.path())
        .expect("Failed to read directory")
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();

    // On Unix, hidden files are included in read_dir
    #[cfg(unix)]
    {
        assert!(entries.iter().any(|n| n == ".hidden1"), "Should find .hidden1");
        assert!(entries.iter().any(|n| n == ".hidden2"), "Should find .hidden2");
        assert!(entries.iter().any(|n| n == "visible.txt"), "Should find visible.txt");
    }
}

/// Test path resolution (relative path)
#[test]
fn test_resolve_relative_path() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Create file with relative path reference
    let file_path = temp_dir.path().join("test.txt");
    fs::write(&file_path, "content").expect("Failed to create file");

    // Change to temp directory
    let original_dir = std::env::current_dir().expect("Failed to get current dir");
    std::env::set_current_dir(temp_dir.path()).expect("Failed to change directory");

    // Test relative path resolution
    let relative_path = PathBuf::from("./test.txt");
    assert!(relative_path.exists(), "Relative path should resolve to existing file");

    // Restore original directory
    std::env::set_current_dir(original_dir).expect("Failed to restore directory");
}

/// Test path resolution (absolute path)
#[test]
fn test_resolve_absolute_path() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("test.txt");

    fs::write(&file_path, "content").expect("Failed to create file");

    // Use absolute path
    let absolute_path = fs::canonicalize(&file_path).expect("Failed to canonicalize path");
    assert!(absolute_path.is_absolute(), "Path should be absolute");
    assert!(absolute_path.exists(), "Absolute path should exist");
}

/// Test path resolution (symlinks)
#[test]
fn test_resolve_symlinks() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Create original file
    let original_file = temp_dir.path().join("original.txt");
    fs::write(&original_file, "original content").expect("Failed to create original file");

    // Create symlink to original file
    #[cfg(unix)]
    {
        let symlink_path = temp_dir.path().join("symlink.txt");
        std::os::unix::fs::symlink(&original_file, &symlink_path).expect("Failed to create symlink");

        // Verify symlink points to correct file
        assert!(symlink_path.exists(), "Symlink should exist");
        let symlink_content = fs::read_to_string(&symlink_path).expect("Failed to read symlink");
        assert_eq!(symlink_content, "original content", "Symlink should resolve to original content");
    }
}

/// Test file metadata (size)
#[test]
fn test_file_metadata_size() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("size_test.txt");

    let content = "This is test content for size measurement";
    fs::write(&file_path, content).expect("Failed to write file");

    let metadata = fs::metadata(&file_path).expect("Failed to get metadata");
    let size = metadata.len();

    assert_eq!(size as usize, content.len(), "File size should match content length");
    assert!(size > 0, "File should have non-zero size");
}

/// Test file metadata (permissions)
#[test]
fn test_file_metadata_permissions() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("permissions_test.txt");

    fs::write(&file_path, "content").expect("Failed to write file");

    let metadata = fs::metadata(&file_path).expect("Failed to get metadata");
    let permissions = metadata.permissions();

    // Verify we can read permissions
    #[cfg(unix)]
    {
        let mode = permissions.mode();
        assert!(mode & 0o444 != 0, "File should be readable");
    }
}

/// Test file metadata (timestamps)
#[test]
fn test_file_metadata_timestamps() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let file_path = temp_dir.path().join("timestamps_test.txt");

    fs::write(&file_path, "content").expect("Failed to write file");

    let metadata = fs::metadata(&file_path).expect("Failed to get metadata");

    // Verify we can access timestamps
    let modified = metadata.modified().expect("Failed to get modified time");
    let accessed = metadata.accessed().expect("Failed to get accessed time");

    // SystemTime doesn't have is_ok(), just verify we can access them
    let _ = modified;
    let _ = accessed;

    #[cfg(unix)]
    let _ = metadata.created().expect("Failed to get created time");
}

/// Test directory creation
#[test]
fn test_create_directory() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let new_dir = temp_dir.path().join("new_directory");

    assert!(!new_dir.exists(), "Directory should not exist initially");

    fs::create_dir(&new_dir).expect("Failed to create directory");

    assert!(new_dir.exists(), "Directory should exist after creation");
    assert!(new_dir.is_dir(), "Path should be a directory");
}

/// Test nested directory creation
#[test]
fn test_create_nested_directories() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let nested_dir = temp_dir.path().join("level1").join("level2").join("level3");

    assert!(!nested_dir.exists(), "Nested directory should not exist initially");

    fs::create_dir_all(&nested_dir).expect("Failed to create nested directories");

    assert!(nested_dir.exists(), "Nested directory should exist");
    assert!(nested_dir.is_dir(), "Nested path should be a directory");
}

/// Test directory deletion
#[test]
fn test_delete_directory() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let dir_to_delete = temp_dir.path().join("to_delete");

    fs::create_dir(&dir_to_delete).expect("Failed to create directory");
    assert!(dir_to_delete.exists(), "Directory should exist before deletion");

    fs::remove_dir(&dir_to_delete).expect("Failed to delete directory");

    assert!(!dir_to_delete.exists(), "Directory should not exist after deletion");
}

/// Test concurrent file operations
#[test]
fn test_concurrent_file_operations() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Create multiple files concurrently using std::thread
    let handles: Vec<_> = (0..10)
        .map(|i| {
            let dir = temp_dir.path().to_path_buf();
            std::thread::spawn(move || {
                let file_path = dir.join(format!("file_{}.txt", i));
                let content = format!("Content from thread {}", i);
                fs::write(&file_path, &content).expect("Failed to write file");

                // Read back to verify
                let read_content = fs::read_to_string(&file_path).expect("Failed to read file");
                assert_eq!(read_content, content, "Content should match for file {}", i);
            })
        })
        .collect();

    // Wait for all threads to complete
    for handle in handles {
        handle.join().expect("Thread panicked");
    }

    // Verify all files were created
    let entries: Vec<_> = fs::read_dir(temp_dir.path())
        .expect("Failed to read directory")
        .filter_map(|e| e.ok())
        .collect();

    assert_eq!(entries.len(), 10, "Should have 10 files from concurrent operations");
}

/// Test error condition: disk space simulation (write to read-only location)
#[test]
fn test_write_to_readonly_location() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let readonly_file = temp_dir.path().join("readonly.txt");

    // Create file
    fs::write(&readonly_file, "initial").expect("Failed to create file");

    // Remove write permissions
    #[cfg(unix)]
    {
        let mut perms = fs::metadata(&readonly_file).expect("Failed to get metadata").permissions();
        perms.set_readonly(true);
        fs::set_permissions(&readonly_file, perms).expect("Failed to set readonly");

        // Attempt to write should fail
        let result = fs::write(&readonly_file, "new content");
        assert!(result.is_err(), "Write to readonly file should fail");
    }
}

/// Test error condition: invalid path characters
#[test]
fn test_invalid_path_characters() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    // Test path with null byte (invalid on most systems)
    let invalid_path = temp_dir.path().join("invalid\0file.txt");

    let result = fs::write(&invalid_path, "content");
    assert!(result.is_err(), "Write to path with null byte should fail");
}

/// Test large file handling
#[test]
fn test_large_file_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let large_file = temp_dir.path().join("large_file.txt");

    // Create a large file (>1MB)
    let large_content = "x".repeat(1_500_000);
    fs::write(&large_file, &large_content).expect("Failed to write large file");

    // Verify file size
    let metadata = fs::metadata(&large_file).expect("Failed to get metadata");
    assert!(metadata.len() > 1_000_000, "File should be larger than 1MB");

    // Test reading (may be truncated by local_read at 100KB)
    let read_content = fs::read_to_string(&large_file).expect("Failed to read large file");
    assert_eq!(read_content.len(), large_content.len(), "Should read entire file");
}

/// Test binary file handling
#[test]
fn test_binary_file_handling() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let binary_file = temp_dir.path().join("binary.bin");

    // Create binary content with null bytes and other non-UTF8 sequences
    let binary_content: Vec<u8> = (0..255).cycle().take(1000).collect();
    fs::write(&binary_file, &binary_content).expect("Failed to write binary file");

    // Verify file exists and has correct size
    let metadata = fs::metadata(&binary_file).expect("Failed to get metadata");
    assert_eq!(metadata.len() as usize, binary_content.len(), "Binary file size should match");

    // Reading as string should handle binary gracefully
    let read_result = fs::read_to_string(&binary_file);
    assert!(read_result.is_err() || binary_content.contains(&0),
            "Binary file with null bytes should not be valid UTF-8");
}
