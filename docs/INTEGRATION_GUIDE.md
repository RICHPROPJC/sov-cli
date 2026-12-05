# sov-cli Integration Guide

**Version:** 2.1.0
**Last Updated:** 2026-04-23

This guide explains how to integrate sov-cli with external systems, including CI/CD pipelines, automation workflows, containerized environments, and monitoring infrastructure.

---

## Table of Contents

1. [CI/CD Pipeline Integration](#cicd-integration)
2. [Shell Script Automation](#shell-script-automation)
3. [Docker Container Usage](#docker-container-usage)
4. [Kubernetes Deployment](#kubernetes-deployment)
5. [Logging and Monitoring](#logging-and-monitoring)
6. [Secrets Management](#secrets-management)
7. [Custom Tool Integration](#custom-tool-integration)
8. [API Automation Workflows](#api-automation-workflows)

---

## CI/CD Integration

### GitHub Actions

sov-cli integrates seamlessly with GitHub Actions for automated testing, release management, and deployment workflows.

#### Basic Integration Example

```yaml
name: CI/CD Pipeline

on:
  push:
    branches: [ main ]
  pull_request:
    branches: [ main ]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy

      - name: Install sov-cli from source
        run: cargo install --path .

      - name: Run health check
        run: sov-cli doctor

      - name: Verify installation
        run: sov-cli --version
```

#### Using sov-cli in CI Tests

```yaml
- name: Run integration tests with sov-cli
  run: |
    # Test web search functionality
    sov-cli search "rust programming" --output json > search_results.json

    # Verify JSON output
    jq '.results | length > 0' search_results.json

    # Test GitHub operations
    sov-cli github list --repo "sov-matrix/sov-cli" --max-results 10

    # Test local file operations
    echo "test content" | sov-cli local write --output /tmp/test_file.txt
    sov-cli local read --input /tmp/test_file.txt
```

#### Release Automation

```yaml
- name: Build and test with sov-cli
  run: |
    # Run comprehensive test suite
    sov-cli compute --prompt "Verify build integrity" --provider openai

    # Generate release notes
    sov-cli search "sov-cli v2.1.0 features" --format markdown >> RELEASE_NOTES.md

    # Verify all tools are functional
    sov-cli tools list
```

### GitLab CI

```yaml
stages:
  - test
  - build
  - deploy

test:sov-cli:
  stage: test
  image: rust:latest
  script:
    - cargo install --path .
    - sov-cli doctor
    - sov-cli search "test query" --output json
    - sov-cli github list --repo "$CI_PROJECT_PATH"
  artifacts:
    paths:
      - search_results.json
```

### Jenkins Pipeline

```groovy
pipeline {
    agent any

    stages {
        stage('Build & Test') {
            steps {
                sh 'cargo install --path .'
                sh 'sov-cli doctor'
            }
        }

        stage('Integration Tests') {
            steps {
                sh '''
                    sov-cli search "jenkins integration" --output json > results.json
                    sov-cli local read --input results.json
                '''
            }
        }

        stage('Deploy') {
            when {
                branch 'main'
            }
            steps {
                sh 'sov-cli compute --prompt "Prepare deployment" --provider openai'
            }
        }
    }
}
```

---

## Shell Script Automation

### Cron Job Automation

Schedule periodic tasks using sov-cli with cron:

```bash
# Add to crontab with: crontab -e

# Daily health check at 2 AM
0 2 * * * /usr/local/bin/sov-cli doctor > /var/log/sov-cli-health.log 2>&1

# Weekly repository scan (Sundays at 3 AM)
0 3 * * 0 /usr/local/bin/sov-cli github list --repo "myorg/myrepo" --format json > /backups/repo_scan.json

# Hourly web monitoring
0 * * * * /usr/local/bin/sov-cli search "site:example.com error" --output json >> /var/log/site_monitor.log
```

### Shell Script Functions

Create reusable shell functions in your scripts:

```bash
#!/bin/bash

# sov-cli helper functions

 SovSearch() {
    local query="$1"
    local output_format="${2:-text}"

    sov-cli search "$query" --output "$output_format"
}

 SovHealthCheck() {
    local health_status=$(sov-cli doctor --quiet)

    if [ $? -eq 0 ]; then
        echo "✅ sov-cli is healthy"
        return 0
    else
        echo "❌ sov-cli health check failed"
        return 1
    fi
}

 SovBackupRepo() {
    local repo="$1"
    local backup_dir="$2"

    sov-cli github clone "$repo" --output "$backup_dir"
    sov-cli github list --repo "$repo" --format json > "$backup_dir/metadata.json"
}

# Usage examples
SovSearch "rust async programming" json
SovHealthCheck
SovBackupRepo "sov-matrix/sov-cli" "/backups/sov-cli"
```

### Automation Pipeline Example

```bash
#!/bin/bash
# automated-research.sh - Research pipeline using sov-cli

set -e

RESEARCH_TOPIC="${1:-artificial intelligence}"
OUTPUT_DIR="./research_results"
TIMESTAMP=$(date +%Y%m%d_%H%M%S)

# Create output directory
mkdir -p "$OUTPUT_DIR"

echo "Starting research on: $RESEARCH_TOPIC"

# Step 1: Gather web search results
echo "Gathering web search results..."
sov-cli search "$RESEARCH_TOPIC" --output json > "$OUTPUT_DIR/search_${TIMESTAMP}.json"

# Step 2: Fetch GitHub repositories
echo "Finding relevant GitHub repositories..."
sov-cli github search "$RESEARCH_TOPIC" --max-results 20 --format json > "$OUTPUT_DIR/github_${TIMESTAMP}.json"

# Step 3: Analyze with compute
echo "Analyzing results..."
sov-cli compute --prompt "Summarize research findings about $RESEARCH_TOPIC" \
    --input "$OUTPUT_DIR/search_${TIMESTAMP}.json" \
    --output "$OUTPUT_DIR/analysis_${TIMESTAMP}.md"

# Step 4: Generate report
echo "Generating final report..."
cat > "$OUTPUT_DIR/report_${TIMESTAMP}.md" << EOF
# Research Report: $RESEARCH_TOPIC

**Generated:** $(date)
**Source:** sov-cli automation

## Search Results
$(jq -r '.results[] | "- \(.title)"' "$OUTPUT_DIR/search_${TIMESTAMP}.json")

## GitHub Repositories
$(jq -r '.items[] | "- [\(.name)](\(.html_url))"' "$OUTPUT_DIR/github_${TIMESTAMP}.json")

## Analysis
$(cat "$OUTPUT_DIR/analysis_${TIMESTAMP}.md")
EOF

echo "Research complete! Report saved to: $OUTPUT_DIR/report_${TIMESTAMP}.md"
```

---

## Docker Container Usage

### Building the Image

Use the provided Dockerfile to build a containerized version:

```bash
# Build from source
docker build -t sov-cli:latest .

# Build with custom tag
docker build -t sov-cli:v2.1.0 .

# Build without cache
docker build --no-cache -t sov-cli:latest .
```

### Running Containers

#### Interactive Shell

```bash
# Run with interactive shell
docker run -it --rm sov-cli:latest /bin/bash

# Run with mounted config directory
docker run -it --rm \
    -v $(pwd)/sovereign.toml:/home/sovuser/.config/sov-cli/sovereign.toml:ro \
    sov-cli:latest /bin/bash
```

#### One-Off Commands

```bash
# Run health check
docker run --rm sov-cli:latest doctor

# Run search query
docker run --rm sov-cli:latest search "docker containers"

# List tools
docker run --rm sov-cli:latest tools list
```

#### Production Service

```bash
# Start production service
docker-compose up -d production

# View logs
docker-compose logs -f production

# Stop service
docker-compose down
```

### Docker Compose Integration

```yaml
services:
  sov-cli:
    build: .
    image: sov-cli:latest
    container_name: sov-cli-prod
    restart: unless-stopped
    environment:
      - SOV_CONFIG_HOME=/home/sovuser/.config/sov-cli
      - RUST_LOG=info
    volumes:
      - ./config/sovereign.toml:/home/sovuser/.config/sov-cli/sovereign.toml:ro
      - sov-cache:/home/sovuser/.cache/sov-cli
    healthcheck:
      test: ["CMD", "sov-cli", "doctor"]
      interval: 30s
      timeout: 10s
      retries: 3
    deploy:
      resources:
        limits:
          cpus: '1'
          memory: 512M
```

### Multi-Stage Build for CI/CD

```dockerfile
# Stage 1: Build
FROM rust:slim as builder
WORKDIR /build
COPY . .
RUN cargo build --release

# Stage 2: Runtime
FROM debian:stable-slim
RUN apt-get update && apt-get install -y ca-certificates libxdo3
COPY --from=builder /build/target/release/sov-cli /usr/local/bin/
ENTRYPOINT ["sov-cli"]
```

---

## Kubernetes Deployment

### Deployment Manifest

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: sov-cli
  labels:
    app: sov-cli
spec:
  replicas: 1
  selector:
    matchLabels:
      app: sov-cli
  template:
    metadata:
      labels:
        app: sov-cli
    spec:
      containers:
      - name: sov-cli
        image: sov-cli:latest
        imagePullPolicy: Always
        command: ["sov-cli"]
        args: ["--help"]
        env:
        - name: SOV_CONFIG_HOME
          value: "/home/sovuser/.config/sov-cli"
        - name: RUST_LOG
          value: "info"
        volumeMounts:
        - name: config
          mountPath: /home/sovuser/.config/sov-cli
          readOnly: true
        - name: cache
          mountPath: /home/sovuser/.cache/sov-cli
        resources:
          requests:
            memory: "128Mi"
            cpu: "250m"
          limits:
            memory: "512Mi"
            cpu: "1000m"
        livenessProbe:
          exec:
            command:
            - sov-cli
            - doctor
          initialDelaySeconds: 5
          periodSeconds: 30
        readinessProbe:
          exec:
            command:
            - sov-cli
            - version
          initialDelaySeconds: 5
          periodSeconds: 10
      volumes:
      - name: config
        configMap:
          name: sov-cli-config
      - name: cache
        emptyDir: {}
---
apiVersion: v1
kind: ConfigMap
metadata:
  name: sov-cli-config
data:
  sovereign.toml: |
    # sov-cli configuration
    search_url = "http://searxng:8888"
    vision_port_see = 8081
    vision_port_ocr = 8082
    vision_port_agent = 8083
```

### Kubernetes Job for Batch Processing

```yaml
apiVersion: batch/v1
kind: Job
metadata:
  name: sov-cli-batch-job
spec:
  template:
    spec:
      containers:
      - name: sov-cli
        image: sov-cli:latest
        command:
        - sov-cli
        - search
        - --query
        - "kubernetes deployment"
        - --output
        - json
        volumeMounts:
        - name: output
          mountPath: /output
      volumes:
      - name: output
        persistentVolumeClaim:
          claimName: sov-cli-output
      restartPolicy: Never
  backoffLimit: 3
```

### CronJob Integration

```yaml
apiVersion: batch/v1
kind: CronJob
metadata:
  name: sov-cli-health-check
spec:
  schedule: "0 */6 * * *"  # Every 6 hours
  successfulJobsHistoryLimit: 3
  failedJobsHistoryLimit: 1
  jobTemplate:
    spec:
      template:
        spec:
          containers:
          - name: sov-cli
            image: sov-cli:latest
            command:
            - sov-cli
            - doctor
            - --quiet
          restartPolicy: OnFailure
```

---

## Logging and Monitoring

### Structured Logging

sov-cli supports structured logging output for integration with log aggregation systems:

```bash
# JSON logging for parsing
export RUST_LOG=json
sov-cli search "query" --output json

# Debug level logging
export RUST_LOG=debug
sov-cli github list --repo "example/repo"

# Quiet mode for minimal output
sov-cli doctor --quiet
```

### Log Aggregation

#### Fluentd Integration

```xml
<source>
  @type tail
  path /var/log/sov-cli/*.log
  pos_file /var/log/fluentd-sov-cli.pos
  tag sov-cli.*
  <parse>
    @type json
  </parse>
</source>

<match sov-cli.**>
  @type elasticsearch
  host elasticsearch
  port 9200
  logstash_format true
  logstash_prefix sov-cli
</match>
```

#### Prometheus Metrics

```yaml
# prometheus.yml
scrape_configs:
  - job_name: 'sov-cli'
    static_configs:
      - targets: ['localhost:9090']
    metrics_path: '/metrics'
```

### Monitoring Dashboard

Grafana dashboard configuration for sov-cli metrics:

```json
{
  "dashboard": {
    "title": "sov-cli Monitoring",
    "panels": [
      {
        "title": "Command Execution Time",
        "targets": [
          {
            "expr": "rate(sov_cli_command_duration_seconds[5m])"
          }
        ]
      },
      {
        "title": "Error Rate",
        "targets": [
          {
            "expr": "rate(sov_cli_errors_total[5m])"
          }
        ]
      }
    ]
  }
}
```

---

## Secrets Management

### Environment Variables

Store sensitive configuration in environment variables:

```bash
# API keys
export SOV_OPENAI_API_KEY="sk-..."
export SOV_ANTHROPIC_API_KEY="sk-ant-..."

# Configuration
export SOV_CONFIG_HOME="/custom/config/path"
export SOV_CACHE_HOME="/custom/cache/path"

# Logging
export RUST_LOG="info"
export RUST_BACKTRACE="1"
```

### HashiCorp Vault Integration

```bash
# Read secrets from Vault
export SOV_OPENAI_API_KEY=$(vault kv get -field=api_key secret/sov-cli/openai)
export SOV_ANTHROPIC_API_KEY=$(vault kv get -field=api_key secret/sov-cli/anthropic)

# Run sov-cli with vault secrets
sov-cli search "secure query" --provider openai
```

### AWS Secrets Manager

```python
#!/usr/bin/env python3
import boto3
import os
import subprocess

def get_secret(secret_name):
    client = boto3.client('secretsmanager')
    response = client.get_secret_value(SecretId=secret_name)
    return response['SecretString']

# Load secrets
openai_key = get_secret('sov-cli/openai-api-key')
anthropic_key = get_secret('sov-cli/anthropic-api-key')

# Set environment variables
os.environ['SOV_OPENAI_API_KEY'] = openai_key
os.environ['SOV_ANTHROPIC_API_KEY'] = anthropic_key

# Run sov-cli
subprocess.run(['sov-cli', 'search', 'query'])
```

### Docker Secrets

```yaml
# docker-compose.yml
version: '3.8'
services:
  sov-cli:
    image: sov-cli:latest
    secrets:
      - openai_api_key
      - anthropic_api_key
    environment:
      - SOV_OPENAI_API_KEY_FILE=/run/secrets/openai_api_key
      - SOV_ANTHROPIC_API_KEY_FILE=/run/secrets/anthropic_api_key

secrets:
  openai_api_key:
    file: ./secrets/openai_key.txt
  anthropic_api_key:
    file: ./secrets/anthropic_key.txt
```

### Kubernetes Secrets

```yaml
apiVersion: v1
kind: Secret
metadata:
  name: sov-cli-secrets
type: Opaque
stringData:
  openai-api-key: "sk-..."
  anthropic-api-key: "sk-ant-..."
---
apiVersion: v1
kind: Pod
spec:
  containers:
  - name: sov-cli
    image: sov-cli:latest
    env:
    - name: SOV_OPENAI_API_KEY
      valueFrom:
        secretKeyRef:
          name: sov-cli-secrets
          key: openai-api-key
    - name: SOV_ANTHROPIC_API_KEY
      valueFrom:
        secretKeyRef:
          name: sov-cli-secrets
          key: anthropic-api-key
```

---

## Custom Tool Integration

### Defining Custom Tools

Extend sov-cli with custom tools using the tool registration system:

```json
{
  "name": "custom_tool",
  "description": "A custom tool for specific automation",
  "input_schema": {
    "type": "object",
    "properties": {
      "query": {
        "type": "string",
        "description": "Search query parameter"
      },
      "max_results": {
        "type": "integer",
        "default": 10,
        "description": "Maximum number of results"
      }
    },
    "required": ["query"]
  }
}
```

### Rust Integration

```rust
use sov_cli::tools::ToolRegistry;
use sov_cli::runtime::Runtime;

// Register custom tool
fn register_custom_tool(runtime: &mut Runtime) {
    let tool_schema = serde_json::json!({
        "name": "my_custom_tool",
        "description": "Performs custom automation",
        "input_schema": {
            "type": "object",
            "properties": {
                "input": {"type": "string"}
            },
            "required": ["input"]
        }
    });

    runtime.register_tool(
        "my_custom_tool",
        tool_schema,
        |input| async move {
            // Custom tool logic
            Ok(serde_json::json!({"result": "processed"}))
        }
    );
}
```

### Python Wrapper

```python
#!/usr/bin/env python3
import subprocess
import json
import sys

class SovCli:
    def __init__(self, binary_path="sov-cli"):
        self.binary_path = binary_path

    def run(self, command, args=None, capture_output=True):
        cmd = [self.binary_path, command]
        if args:
            cmd.extend(args)

        result = subprocess.run(
            cmd,
            capture_output=capture_output,
            text=True
        )

        if result.returncode != 0:
            raise RuntimeError(f"Command failed: {result.stderr}")

        return result.stdout

    def search(self, query, output_format="json"):
        return self.run("search", ["--query", query, "--output", output_format])

    def github_list(self, repo):
        return self.run("github", ["list", "--repo", repo])

    def compute(self, prompt, provider="openai"):
        return self.run("compute", ["--prompt", prompt, "--provider", provider])

# Usage
cli = SovCli()
results = cli.search("rust programming")
data = json.loads(results)
print(data)
```

---

## API Automation Workflows

### REST API Integration

```bash
#!/bin/bash
# API workflow using sov-cli

API_ENDPOINT="https://api.example.com"
QUERY="microservices architecture"

# Step 1: Research topic
SEARCH_RESULTS=$(sov-cli search "$QUERY" --output json)

# Step 2: Generate API request body
REQUEST_BODY=$(echo "$SEARCH_RESULTS" | jq '{
    "query": .query,
    "results": [.results[] | {title, url}]
}')

# Step 3: Make API request
curl -X POST "$API_ENDPOINT/research" \
    -H "Content-Type: application/json" \
    -d "$REQUEST_BODY"

# Step 4: Process response
# (Add your response processing logic here)
```

### Webhook Integration

```bash
#!/bin/bash
# Webhook handler that triggers sov-cli workflows

WEBHOOK_URL="${WEBHOOK_URL:-http://localhost:3000/webhook}"

# Process incoming data
PROCESS_DATA=$(sov-cli compute \
    --prompt "Analyze and summarize this data" \
    --provider openai \
    --input /dev/stdin)

# Send to webhook
curl -X POST "$WEBHOOK_URL" \
    -H "Content-Type: application/json" \
    -d "$PROCESS_DATA"
```

### Batch Processing Pipeline

```bash
#!/bin/bash
# Batch processing multiple queries

INPUT_FILE="queries.txt"
OUTPUT_DIR="batch_results"
PARALLEL_JOBS=4

mkdir -p "$OUTPUT_DIR"

process_query() {
    local query="$1"
    local output_file="$OUTPUT_DIR/$(echo "$query" | tr ' ' '_').json"

    sov-cli search "$query" --output json > "$output_file"
    echo "Processed: $query -> $output_file"
}

export -f process_query
export OUTPUT_DIR

# Process queries in parallel
cat "$INPUT_FILE" | xargs -P "$PARALLEL_JOBS" -I {} bash -c 'process_query "$@"' _ {}

echo "Batch processing complete!"
```

### CI/CD Notification Integration

```yaml
# Send notifications after CI/CD runs
- name: Run analysis with sov-cli
  id: analysis
  run: |
    RESULT=$(sov-cli compute --prompt "Analyze CI/CD results" --provider openai)
    echo "result=$RESULT" >> $GITHUB_OUTPUT

- name: Send Slack notification
  uses: slackapi/slack-github-action@v1
  with:
    webhook-url: ${{ secrets.SLACK_WEBHOOK_URL }}
    payload: |
      {
        "text": "CI/CD Analysis Complete",
        "blocks": [
          {
            "type": "section",
            "text": {
              "type": "mrkdwn",
              "text": "${{ steps.analysis.outputs.result }}"
            }
          }
        ]
      }
```

---

## Advanced Patterns

### Error Handling and Retry Logic

```bash
#!/bin/bash
# Robust automation with retry logic

MAX_RETRIES=3
RETRY_DELAY=5

run_with_retry() {
    local command="$1"
    local attempt=0

    while [ $attempt -lt $MAX_RETRIES ]; do
        if eval "$command"; then
            return 0
        fi

        attempt=$((attempt + 1))
        echo "Attempt $attempt failed, retrying in ${RETRY_DELAY}s..."
        sleep $RETRY_DELAY
    done

    echo "Command failed after $MAX_RETRIES attempts"
    return 1
}

# Usage
run_with_retry "sov-cli search 'unstable query' --output json"
```

### Rate Limiting

```bash
#!/bin/bash
# Rate-limited batch processing

PROCESS_INTERVAL=2  # seconds between requests

process_with_rate_limit() {
    while IFS= read -r query; do
        sov-cli search "$query" --output json
        sleep $PROCESS_INTERVAL
    done < "$1"
}

process_with_rate_limit "queries.txt"
```

### State Management

```bash
#!/bin/bash
# Stateful automation workflow

STATE_FILE="/var/lib/sov-cli/state.json"

load_state() {
    if [ -f "$STATE_FILE" ]; then
        cat "$STATE_FILE"
    else
        echo '{"processed": [], "failed": []}'
    fi
}

save_state() {
    echo "$1" > "$STATE_FILE"
}

# Update state
STATE=$(load_state)
PROCESSED=$(echo "$STATE" | jq '.processed + ["'$1'"]')
NEW_STATE=$(echo "$STATE" | jq '.processed = '$PROCESSED'')
save_state "$NEW_STATE"
```

---

## Troubleshooting Integration Issues

### Common Problems

1. **Path Resolution**: Ensure sov-cli binary is in PATH
   ```bash
   export PATH="$PATH:$HOME/.cargo/bin"
   ```

2. **Permission Errors**: Fix file permissions
   ```bash
   chmod +x /usr/local/bin/sov-cli
   ```

3. **Config File Not Found**: Set correct config path
   ```bash
   export SOV_CONFIG_HOME="/path/to/config"
   ```

4. **Network Issues**: Check proxy settings
   ```bash
   export HTTP_PROXY="http://proxy.example.com:8080"
   export HTTPS_PROXY="http://proxy.example.com:8080"
   ```

### Debug Mode

```bash
# Enable verbose logging
export RUST_LOG=debug
sov-cli search "test query"

# Enable backtrace for errors
export RUST_BACKTRACE=1
sov-cli compute --prompt "test"
```

---

## Best Practices

1. **Security First**
   - Never hardcode API keys in scripts
   - Use environment variables or secret management systems
   - Rotate credentials regularly

2. **Error Handling**
   - Always check exit codes
   - Implement retry logic for network operations
   - Log errors for troubleshooting

3. **Performance**
   - Use JSON output for programmatic access
   - Cache results when appropriate
   - Parallelize independent operations

4. **Monitoring**
   - Log all automation runs
   - Track execution metrics
   - Set up alerts for failures

5. **Testing**
   - Test integrations in staging environments first
   - Use dry-run modes when available
   - Validate outputs before production use

---

## Additional Resources

- [Main Documentation](README.md)
- [API Reference](API_REFERENCE.md)
- [Configuration Guide](CONFIG_REFERENCE.md)
- [Troubleshooting](TROUBLESHOOTING.md)
- [Contributing](CONTRIBUTING_GUIDE.md)

For issues and feature requests, please visit: https://github.com/sov-matrix/sov-cli/issues
