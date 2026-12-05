# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| v2.1.x | :white_check_mark: Yes |
| < v2.1 | :x: No              |

Security updates are provided for the latest v2.1.x release series. Older versions are not supported.

## Reporting a Vulnerability

If you discover a security vulnerability, please report it responsibly.

**Preferred Method:** Send an email to the project maintainers.
**Alternative:** Open a [GitHub Security Advisory](https://github.com/YOUR_ORG/sov-cli/security/advisories) (private by default).

Please include:
- A description of the vulnerability
- Steps to reproduce the issue
- Potential impact assessment
- Any suggested mitigation (if known)

## Disclosure Policy

- We will acknowledge receipt of your report within 48 hours
- We will provide a detailed response within 7 days (or an estimate if more time is needed)
- We will coordinate a release date with you before disclosing
- Security fixes will be released as soon as reasonably possible
- Credits will be given in the release notes (with your permission)

## Scope

This security policy covers:
- The `sov-cli` CLI tool binary and its source code
- Official build scripts and release artifacts
- Core dependencies bundled with the project

**Out of Scope:**
- Third-party API endpoints (e.g., OpenAI, Anthropic, etc.)
- User configurations and credentials
- Operating system vulnerabilities
- Non-official forks or distributions

## Best Practices

Users of `sov-cli` should:
- Keep their installation updated to the latest v2.1.x release
- Review API keys and credentials regularly
- Use configuration files with appropriate file permissions
- Validate untrusted content before processing with agent tools
- Run in isolated environments when processing unknown inputs
