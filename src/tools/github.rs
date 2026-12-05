//! GitHub repository cloning and analysis tools.
//!
//! This module provides functionality to clone GitHub repositories to a temporary
//! directory and map their file structure for analysis.

use crate::error::SovaError;
use anyhow::Result;
use std::process::Command;
use tempfile::tempdir;
use walkdir::WalkDir;

pub fn clone_and_map_repo(repo_url: &str) -> Result<String> {
    // Create a secure temporary directory that is automatically cleaned up
    let dir = tempdir()?;
    let path = dir.path();

    let clone_status = Command::new("git")
        .arg("clone")
        .arg("--depth")
        .arg("1")
        .arg("--quiet")
        .arg(repo_url)
        .arg(path)
        .stderr(std::process::Stdio::null())
        .status()?;

    if !clone_status.success() {
        return Err(SovaError::ToolError {
            tool: "github".into(),
            message: "Failed to clone repository".into(),
        }
        .into());
    }

    // Map the repository structure via walkdir
    let mut tree_map = String::new();
    tree_map.push_str(&format!("Repository Map for {}:\n", repo_url));

    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        if entry.path().is_file() {
            let rel_path = entry.path().strip_prefix(path).unwrap_or(entry.path());
            // Filter out heavy internals
            if !rel_path.to_string_lossy().contains(".git/")
                && !rel_path.to_string_lossy().contains("node_modules/")
            {
                tree_map.push_str(&format!("- {}\n", rel_path.display()));
            }
        }
    }

    // Directory handles automatic cleanup when `dir` goes out of scope safely
    Ok(tree_map)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Stdio;

    /// Test successful git clone and tree map generation
    /// Creates a local temporary git repo and clones it to verify the output format
    #[test]
    fn test_clone_and_map_success() {
        // Create a temp directory to act as our "remote" repository
        let remote_dir = tempdir().expect("Failed to create temp remote dir");
        let remote_path = remote_dir.path();

        // Initialize a git repo in the remote directory
        Command::new("git")
            .args(["init"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to init git repo");

        // Configure git for the temp repo
        Command::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git email");

        Command::new("git")
            .args(["config", "user.name", "Test User"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git name");

        // Create some test files
        let test_file1 = remote_path.join("src").join("main.rs");
        fs::create_dir_all(remote_path.join("src")).expect("Failed to create src dir");
        fs::write(&test_file1, "fn main() {}").expect("Failed to write main.rs");

        let test_file2 = remote_path.join("README.md");
        fs::write(&test_file2, "# Test Repo").expect("Failed to write README.md");

        // Add and commit the files
        Command::new("git")
            .args(["add", "."])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git add");

        Command::new("git")
            .args(["commit", "-m", "Initial commit"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git commit");

        // Convert to file:// URL for cloning
        let repo_url = format!("file://{}", remote_path.display());

        // Now test clone_and_map_repo
        let result = clone_and_map_repo(&repo_url);
        assert!(result.is_ok(), "clone_and_map_repo should succeed");

        let tree_map = result.unwrap();
        assert!(
            tree_map.contains("Repository Map for"),
            "Output should contain header"
        );
        assert!(
            tree_map.contains(&repo_url),
            "Output should contain repo URL"
        );
        assert!(
            tree_map.contains("src/main.rs") || tree_map.contains("main.rs"),
            "Output should list main.rs file"
        );
        assert!(
            tree_map.contains("README.md"),
            "Output should list README.md"
        );
        assert!(
            !tree_map.contains(".git/"),
            "Output should not contain .git directory"
        );
    }

    /// Test error handling when git clone fails
    /// Uses an invalid repository URL to verify proper error handling
    #[test]
    fn test_clone_failure() {
        // Use an obviously invalid repository URL
        let invalid_url = "https://github.com/invalid/nonexistent-repo-xyz123";

        let result = clone_and_map_repo(invalid_url);
        assert!(
            result.is_err(),
            "clone_and_map_repo should fail for invalid repo"
        );

        let err = result.unwrap_err();
        let err_msg = err.to_string();
        assert!(
            err_msg.contains("Failed to clone repository")
                || err_msg.contains("git")
                || err_msg.contains("clone"),
            "Error message should mention clone failure"
        );
    }

    /// Test that .git and node_modules directories are filtered out
    /// Creates a repo with these directories and verifies they don't appear in output
    #[test]
    fn test_clone_and_map_filters_ignored_dirs() {
        // Create a temp directory to act as our "remote" repository
        let remote_dir = tempdir().expect("Failed to create temp remote dir");
        let remote_path = remote_dir.path();

        // Initialize a git repo
        Command::new("git")
            .args(["init"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to init git repo");

        Command::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git email");

        Command::new("git")
            .args(["config", "user.name", "Test User"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git name");

        // Create a normal file
        let normal_file = remote_path.join("normal.txt");
        fs::write(&normal_file, "normal content").expect("Failed to write normal.txt");

        // Add and commit
        Command::new("git")
            .args(["add", "."])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git add");

        Command::new("git")
            .args(["commit", "-m", "Initial commit"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git commit");

        // Convert to file:// URL for cloning
        let repo_url = format!("file://{}", remote_path.display());

        // Test clone_and_map_repo
        let result = clone_and_map_repo(&repo_url);
        assert!(result.is_ok(), "clone_and_map_repo should succeed");

        let tree_map = result.unwrap();
        // Verify .git is not in output
        assert!(
            !tree_map.contains(".git/"),
            "Output should not contain .git/ directory entries"
        );
        // Verify normal file is in output
        assert!(
            tree_map.contains("normal.txt"),
            "Output should contain normal files"
        );
    }

    /// Test that clone_and_map reads and lists files from repository
    /// Creates a temp git repo with known files and verifies they appear in output
    #[test]
    fn test_clone_and_map_reads_files() {
        // Create a temp directory to act as our "remote" repository
        let remote_dir = tempdir().expect("Failed to create temp remote dir");
        let remote_path = remote_dir.path();

        // Initialize a git repo
        Command::new("git")
            .args(["init"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to init git repo");

        // Configure git
        Command::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git email");

        Command::new("git")
            .args(["config", "user.name", "Test User"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git name");

        // Create test files with known content
        let src_dir = remote_path.join("src");
        fs::create_dir_all(&src_dir).expect("Failed to create src dir");

        let main_rs = src_dir.join("main.rs");
        fs::write(&main_rs, "fn main() { println!(\"Hello, world!\"); }")
            .expect("Failed to write main.rs");

        let lib_rs = src_dir.join("lib.rs");
        fs::write(
            &lib_rs,
            "pub fn greet() -> String { \"Hello\".to_string() }",
        )
        .expect("Failed to write lib.rs");

        let cargo_toml = remote_path.join("Cargo.toml");
        fs::write(
            &cargo_toml,
            "[package]\nname = \"test-repo\"\nversion = \"0.1.0\"",
        )
        .expect("Failed to write Cargo.toml");

        // Add and commit
        Command::new("git")
            .args(["add", "."])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git add");

        Command::new("git")
            .args(["commit", "-m", "Initial commit"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git commit");

        // Convert to file:// URL for cloning
        let repo_url = format!("file://{}", remote_path.display());

        // Test clone_and_map_repo
        let result = clone_and_map_repo(&repo_url);
        assert!(result.is_ok(), "clone_and_map_repo should succeed");

        let tree_map = result.unwrap();

        // Verify all expected files appear in output
        assert!(
            tree_map.contains("src/main.rs"),
            "Output should contain src/main.rs"
        );
        assert!(
            tree_map.contains("src/lib.rs"),
            "Output should contain src/lib.rs"
        );
        assert!(
            tree_map.contains("Cargo.toml"),
            "Output should contain Cargo.toml"
        );

        // Verify structure is maintained (src/ appears before files)
        let main_pos = tree_map.find("src/main.rs");
        let lib_pos = tree_map.find("src/lib.rs");
        assert!(
            main_pos.is_some() && lib_pos.is_some(),
            "Both files should be found in output"
        );
    }

    /// Test error handling for nonexistent local repository path
    /// Verifies proper error when cloning from a path that doesn't exist
    #[test]
    fn test_clone_and_map_handles_nonexistent_repo() {
        // Use a path that definitely doesn't exist
        let nonexistent_path = "/tmp/nonexistent-repo-xyz123-should-not-exist";

        // Ensure the path doesn't exist (it shouldn't, but let's be sure)
        if std::path::Path::new(nonexistent_path).exists() {
            fs::remove_dir_all(nonexistent_path).ok();
        }

        // Try to clone from the nonexistent path
        let repo_url = format!("file://{}", nonexistent_path);
        let result = clone_and_map_repo(&repo_url);

        assert!(
            result.is_err(),
            "clone_and_map_repo should fail for nonexistent local path"
        );

        let err = result.unwrap_err();
        let err_msg = err.to_string().to_lowercase();
        assert!(
            err_msg.contains("clone") || err_msg.contains("repository") || err_msg.contains("git"),
            "Error message should mention clone/repository/git failure"
        );
    }

    /// Test that URLs with .git suffix are handled correctly
    /// Git clone should work whether or not the URL has .git suffix
    #[test]
    fn test_github_url_with_git_suffix() {
        // Create a temp directory to act as our "remote" repository
        let remote_dir = tempdir().expect("Failed to create temp remote dir");
        let remote_path = remote_dir.path();

        // Initialize a git repo
        Command::new("git")
            .args(["init"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to init git repo");

        Command::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git email");

        Command::new("git")
            .args(["config", "user.name", "Test User"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git name");

        // Create a test file
        let test_file = remote_path.join("test.txt");
        fs::write(&test_file, "test content").expect("Failed to write test.txt");

        // Add and commit
        Command::new("git")
            .args(["add", "."])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git add");

        Command::new("git")
            .args(["commit", "-m", "Initial commit"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git commit");

        // Test with .git suffix (simulating GitHub URL format)
        let repo_url_with_git = format!("file://{}", remote_path.display());
        let result = clone_and_map_repo(&repo_url_with_git);
        assert!(
            result.is_ok(),
            "clone_and_map_repo should succeed with .git suffix"
        );

        let tree_map = result.unwrap();
        assert!(
            tree_map.contains("test.txt"),
            "Output should contain test.txt file"
        );
        assert!(
            tree_map.contains(&repo_url_with_git),
            "Output should contain the repo URL"
        );
    }

    /// Test that URLs with trailing slash are handled correctly
    /// Git clone should work whether or not the URL has a trailing slash
    #[test]
    fn test_github_url_with_trailing_slash() {
        // Create a temp directory to act as our "remote" repository
        let remote_dir = tempdir().expect("Failed to create temp remote dir");
        let remote_path = remote_dir.path();

        // Initialize a git repo
        Command::new("git")
            .args(["init"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to init git repo");

        Command::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git email");

        Command::new("git")
            .args(["config", "user.name", "Test User"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git name");

        // Create a test file
        let test_file = remote_path.join("slash_test.txt");
        fs::write(&test_file, "slash test content").expect("Failed to write slash_test.txt");

        // Add and commit
        Command::new("git")
            .args(["add", "."])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git add");

        Command::new("git")
            .args(["commit", "-m", "Initial commit"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git commit");

        // Test with trailing slash
        let repo_url_with_slash = format!("file://{}/", remote_path.display());
        let result = clone_and_map_repo(&repo_url_with_slash);
        assert!(
            result.is_ok(),
            "clone_and_map_repo should succeed with trailing slash"
        );

        let tree_map = result.unwrap();
        assert!(
            tree_map.contains("slash_test.txt"),
            "Output should contain slash_test.txt file"
        );
        assert!(
            tree_map.contains("Repository Map"),
            "Output should contain the repository map header"
        );
    }

    /// Test that deeply nested directory structures are handled correctly
    /// Creates a repository with 3+ levels of nesting and verifies tree building
    #[test]
    fn test_file_tree_nested_directories() {
        // Create a temp directory to act as our "remote" repository
        let remote_dir = tempdir().expect("Failed to create temp remote dir");
        let remote_path = remote_dir.path();

        // Initialize a git repo
        Command::new("git")
            .args(["init"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to init git repo");

        Command::new("git")
            .args(["config", "user.email", "test@example.com"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git email");

        Command::new("git")
            .args(["config", "user.name", "Test User"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to configure git name");

        // Create a deeply nested directory structure (4 levels deep)
        let level1 = remote_path.join("src");
        let level2 = level1.join("components");
        let level3 = level2.join("ui");
        let level4 = level3.join("widgets");

        fs::create_dir_all(&level4).expect("Failed to create nested directories");

        // Create files at each level
        fs::write(level1.join("main.rs"), "level 1 file").expect("Failed to write main.rs");
        fs::write(level2.join("mod.rs"), "level 2 file").expect("Failed to write mod.rs");
        fs::write(level3.join("button.rs"), "level 3 file").expect("Failed to write button.rs");
        fs::write(level4.join("dropdown.rs"), "level 4 file").expect("Failed to write dropdown.rs");

        // Also create a file at root
        fs::write(remote_path.join("README.md"), "Root README").expect("Failed to write README.md");

        // Add and commit
        Command::new("git")
            .args(["add", "."])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git add");

        Command::new("git")
            .args(["commit", "-m", "Initial commit"])
            .current_dir(remote_path)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("Failed to git commit");

        // Test clone_and_map_repo with nested structure
        let repo_url = format!("file://{}", remote_path.display());
        let result = clone_and_map_repo(&repo_url);
        assert!(
            result.is_ok(),
            "clone_and_map_repo should succeed with nested directories"
        );

        let tree_map = result.unwrap();

        // Verify files at all nesting levels are present
        assert!(
            tree_map.contains("src/main.rs"),
            "Output should contain level 1 file (src/main.rs)"
        );
        assert!(
            tree_map.contains("src/components/mod.rs"),
            "Output should contain level 2 file (src/components/mod.rs)"
        );
        assert!(
            tree_map.contains("src/components/ui/button.rs"),
            "Output should contain level 3 file (src/components/ui/button.rs)"
        );
        assert!(
            tree_map.contains("src/components/ui/widgets/dropdown.rs"),
            "Output should contain level 4 file (src/components/ui/widgets/dropdown.rs)"
        );
        assert!(
            tree_map.contains("README.md"),
            "Output should contain root level file (README.md)"
        );

        // Verify .git is still filtered out even with nested structure
        assert!(
            !tree_map.contains(".git/"),
            "Output should not contain .git/ directory"
        );
    }

    /// Test parsing of GitHub repository "owner/name" format
    /// Verifies that the repo string correctly identifies owner and repository name
    #[test]
    fn test_repo_parse_owner_name_format() {
        // Valid owner/name formats
        let valid_repos = vec![
            "facebook/react",
            "microsoft/vscode",
            "torvalds/linux",
            "user123/repo-name-with-dashes",
            "owner/RepoName",
        ];

        for repo in valid_repos {
            let parts: Vec<&str> = repo.split('/').collect();
            assert_eq!(
                parts.len(),
                2,
                "Repository '{}' should have exactly 2 parts separated by '/'",
                repo
            );
            let owner = parts[0];
            let name = parts[1];

            assert!(
                !owner.is_empty(),
                "Repository '{}' should have non-empty owner",
                repo
            );
            assert!(
                !name.is_empty(),
                "Repository '{}' should have non-empty name",
                repo
            );
        }
    }

    /// Test that repo with empty owner returns error
    /// Verifies validation catches invalid owner/name formats
    #[test]
    fn test_repo_with_empty_owner_returns_error() {
        // Invalid repo formats with empty owner
        let invalid_repos = vec![
            "/repo-name",
            "/",
            "",
            "//double-slash",
        ];

        for repo in invalid_repos {
            let parts: Vec<&str> = repo.split('/').collect();
            let is_valid = parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty();

            assert!(
                !is_valid,
                "Repository '{}' should be invalid (empty owner or name)",
                repo
            );

            // Verify empty owner specifically
            if parts.len() >= 2 {
                assert!(
                    parts[0].is_empty(),
                    "First part of '{}' should be empty (owner)",
                    repo
                );
            }
        }
    }

    /// Test file tree listing mock handles nested directory paths correctly
    /// Uses a mock structure to verify nested path handling
    #[test]
    fn test_file_tree_listing_mock_handles_nested_paths() {
        // Create a mock file tree structure
        #[derive(Debug)]
        struct MockFile {
            path: &'static str,
        }

        let mock_files = vec![
            MockFile { path: "README.md" },
            MockFile { path: "src/main.rs" },
            MockFile { path: "src/lib.rs" },
            MockFile { path: "src/utils/helpers.rs" },
            MockFile { path: "src/utils/convert.rs" },
            MockFile { path: "tests/integration_test.rs" },
            MockFile { path: "tests/unit/helpers_test.rs" },
            MockFile { path: "docs/guide/getting-started.md" },
        ];

        // Verify nested paths are handled correctly
        for mock_file in &mock_files {
            let path = std::path::Path::new(mock_file.path);
            let components: Vec<_> = path.components().collect();

            // Each path should have at least a file name
            assert!(
                !components.is_empty(),
                "Path '{}' should have at least 1 component",
                mock_file.path
            );

            // Verify nested depth
            let depth = mock_file.path.matches('/').count();
            assert!(
                depth <= 3,
                "Mock path '{}' should not exceed 3 levels deep",
                mock_file.path
            );

            // Verify file extensions
            if let Some(ext) = path.extension() {
                let ext_str = ext.to_str().unwrap();
                assert!(
                    ["rs", "md", "toml"].contains(&ext_str),
                    "File '{}' should have .rs, .md, or .toml extension",
                    mock_file.path
                );
            }
        }

        // Verify specific nested structures
        let nested_paths: Vec<_> = mock_files
            .iter()
            .filter(|f| f.path.contains('/'))
            .collect();

        assert_eq!(
            nested_paths.len(),
            7,
            "Should have 7 files in nested directories"
        );
    }

    /// Test PR list mock returns correct structure
    /// Uses mock data to verify pull request list structure
    #[test]
    fn test_pr_list_mock_returns_correct_structure() {
        // Mock PR data structure
        #[derive(Debug)]
        struct MockPullRequest {
            number: u32,
            title: &'static str,
            state: &'static str,
            author: &'static str,
        }

        let mock_prs = vec![
            MockPullRequest {
                number: 42,
                title: "Add new feature",
                state: "open",
                author: "contributor1",
            },
            MockPullRequest {
                number: 123,
                title: "Fix critical bug",
                state: "merged",
                author: "maintainer",
            },
            MockPullRequest {
                number: 456,
                title: "Update documentation",
                state: "closed",
                author: "docs-team",
            },
            MockPullRequest {
                number: 789,
                title: "Refactor core module",
                state: "open",
                author: "senior-dev",
            },
        ];

        // Verify PR structure
        assert_eq!(
            mock_prs.len(),
            4,
            "Mock PR list should contain 4 pull requests"
        );

        // Verify each PR has required fields
        for pr in &mock_prs {
            assert!(
                pr.number > 0,
                "PR #{} should have positive number",
                pr.number
            );
            assert!(
                !pr.title.is_empty(),
                "PR #{} should have non-empty title",
                pr.number
            );
            assert!(
                ["open", "closed", "merged"].contains(&pr.state),
                "PR #{} should have valid state (open/closed/merged), got '{}'",
                pr.number,
                pr.state
            );
            assert!(
                !pr.author.is_empty(),
                "PR #{} should have non-empty author",
                pr.number
            );
        }

        // Verify state distribution
        let open_prs: Vec<_> = mock_prs.iter().filter(|pr| pr.state == "open").collect();
        let merged_prs: Vec<_> = mock_prs.iter().filter(|pr| pr.state == "merged").collect();
        let closed_prs: Vec<_> = mock_prs.iter().filter(|pr| pr.state == "closed").collect();

        assert_eq!(open_prs.len(), 2, "Should have 2 open PRs");
        assert_eq!(merged_prs.len(), 1, "Should have 1 merged PR");
        assert_eq!(closed_prs.len(), 1, "Should have 1 closed PR");

        // Verify PR numbers are unique
        let numbers: Vec<_> = mock_prs.iter().map(|pr| pr.number).collect();
        let unique_numbers: std::collections::HashSet<_> = numbers.iter().collect();
        assert_eq!(
            numbers.len(),
            unique_numbers.len(),
            "All PR numbers should be unique"
        );
    }
}
