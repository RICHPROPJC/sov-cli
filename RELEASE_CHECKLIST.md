# sov-cli v2.1.0 Release Checklist

**Target Version:** v2.1.0
**Status:** Release Ready
**Last Updated:** 2026-04-23 13:30

---

## Build & Quality

- ✅ Build clean (cargo check 0 errors)
- ✅ Clippy clean (0 warnings)
- ✅ 241 tests pass (0 failed, 0 ignored)
- ✅ LOC ~7874
- ✅ SovaError integration complete in all modules (config/vision/search/compute/web/github/sys/huggingface/cmd)
- ✅ SovaError in cmd/mod.rs (S135)
- ✅ CHANGELOG.md updated
- ✅ README.md updated
- ✅ Shell completion (bash/zsh/fish) (S77)
- ✅ Examples/ directory with usage examples
- ✅ CLI reference documentation (S137)
- ✅ --output flag
- ✅ --quiet flag
- ✅ --stream flag for compute
- ✅ doctor command with --verbose
- ✅ config validate
- ✅ config delete subcommand
- ✅ tools list command
- ✅ version subcommand
- ✅ SECURITY.md created (S185)
- ✅ CODE_OF_CONDUCT.md created (S191)
- ✅ GitHub issue templates created (S186)
- ✅ GitHub PR template created (S187)
- ✅ rust-toolchain.toml created (S190)
- ⬜ ARM64 cross-build for GB10
- ⬜ Manual smoke test all commands
- ⬜ Release tag v2.1.0
- ⬜ Publish binary

---

## Pre-Release Tasks

### Code Quality
- ✅ Run `cargo check` — 0 errors
- ✅ Run `cargo clippy -- -D warnings` — 0 warnings
- ✅ Run `cargo test` — 241 tests pass (0 failed, 0 ignored)
- ✅ Run `cargo fmt --check` — code formatted
- ✅ SovaError integration complete in all modules
- ✅ All CLI integration tests passing (no ignored tests)

### Documentation
- ✅ CHANGELOG.md updated with v2.1.0 changes
- ✅ README.md updated with all commands
- ✅ Shell completion scripts generated (bash/zsh/fish)
- ✅ CLI reference documentation (S137)
- ✅ CONTRIBUTING.md created (S162)
- ✅ Examples/ directory with sample usage
- ✅ SECURITY.md created (S185)
- ✅ CODE_OF_CONDUCT.md created (S191)
- ✅ GitHub issue templates created (S186)
- ✅ GitHub PR template created (S187)
- ✅ rust-toolchain.toml created (S190)

### Feature Verification
- ✅ `sov-cli search` subcommand
- ✅ `sov-cli read` subcommand
- ✅ `sov-cli compute` subcommand with `--stream` flag
- ✅ `sov-cli vision` subcommand with auto-detect
- ✅ `sov-cli act` subcommand
- ✅ `sov-cli github` subcommand
- ✅ `sov-cli hf` subcommand
- ✅ `sov-cli web` subcommand
- ✅ `sov-cli config get/set/delete/validate`
- ✅ `sov-cli doctor` health-check command with `--verbose`
- ✅ `sov-cli tools list` command
- ✅ `sov-cli version` subcommand
- ✅ Shell completion generation
- ✅ Release profile optimization (LTO + strip) in Cargo.toml
- ✅ Placeholder repository URL fixed in Cargo.toml (S160)

---

## Release Tasks

### Build Verification
- ✅ Build release binary: `cargo build --release` — DONE (5.6MB)
- ✅ Verify binary size and performance
- ✅ scripts/release.sh automation script created (S163)
- ✅ scripts/build_arm64.sh ARM64 cross-build script created (S161)
- ⬜ Test binary on target platforms

### Cross-Compilation
- ⬜ ARM64 build for GB10: `cargo build --release --target aarch64-unknown-linux-gnu`
- ✅ ARM64 build automation script created (S161)
- ✅ GB10 build documentation (S167 — pending)

### Smoke Tests
- ⬜ Test all subcommands manually:
  - ⬜ `sov-cli search "test query"`
  - ⬜ `sov-cli read path/to/file`
  - ⬜ `sov-cli compute "2+2"`
  - ⬜ `sov-cli vision image.jpg "describe this"`
  - ⬜ `sov-cli act ls -la`
  - ⬜ `sov-cli github repo owner/name`
  - ⬜ `sov-cli hf download owner/repo`
  - ⬜ `sov-cli config get api_endpoint`
  - ⬜ `sov-cli config set api_endpoint http://localhost:8000`
  - ⬜ `sov-cli config validate`
  - ⬜ `sov-cli doctor --verbose`
  - ⬜ `sov-cli tools list`
  - ⬜ `sov-cli version`
  - ⬜ `sov-cli --help`

### Version & Tag
- ✅ Update version in Cargo.toml to `2.1.0`
- ⬜ Create git tag: `git tag -a v2.1.0 -m "Release v2.1.0"`
- ⬜ Push tag: `git push origin v2.1.0`

### Publishing
- ⬜ Build release binaries for all platforms
- ⬜ Create GitHub Release with:
  - ⬜ Release notes from docs/RELEASE_NOTES_v2.1.0.md (S166 — pending)
  - ⬜ Binaries attached (x86_64, ARM64)
  - ⬜ SHA256 checksums
  - ⬜ Installation instructions
- ⬜ Publish to crates.io (if applicable)

### Documentation Tasks (Completed)
- ✅ S165: Update RELEASE_CHECKLIST.md (2026-04-23 10:00)
- ✅ S166: Create docs/RELEASE_NOTES_v2.1.0.md (2026-04-23 10:00)
- ✅ S167: Create docs/GB10_ARM64_BUILD.md (2026-04-23 10:30)
- ✅ S168: Create docs/QUICKSTART.md (2026-04-23 10:30)

---

## Post-Release

- ⬜ Announce release (channels TBD)
- ⬜ Update website/docs with new version
- ⬜ Monitor for issues

---

## Notes

### Dependencies
- All core dependencies are from crates.io
- No external runtime dependencies required
- Shell completion requires bash-completion/zsh-completion packages

### Platform Support
- Primary: x86_64-unknown-linux-gnu
- Secondary: aarch64-unknown-linux-gnu (GB10)
- Optional: macOS, Windows (not tested)

### Known Limitations
- ARM64 cross-compilation requires proper toolchain setup
- Some tools (like desktop integration) may not work on all platforms
- Vision commands require image processing libraries

### Breaking Changes from v2.0.x
- None — v2.1.0 is a feature release

### Upgrade Path from v2.0.x
- Config format compatible
- No migration required
- Simply replace binary

---

**Checked by:** W5 (zhipu pool, glm-4.7) - Updated 2026-04-23 13:30
**Originally by:** W1 (bailian pool, qwen3-coder-next)
