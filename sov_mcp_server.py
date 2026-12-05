#!/usr/bin/env python3
"""
sov_mcp_server.py
FastMCP wrapper around a locally installed `sov-cli` binary.

Env:
  SOV_CLI_PATH   absolute path to sov-cli (optional; otherwise PATH lookup)
  SOVA_API_HOST  optional host hint for tools (default 127.0.0.1)
"""

from __future__ import annotations

import os
import shutil
import subprocess

from mcp.server.fastmcp import FastMCP

os.environ.setdefault("SOVA_API_HOST", "127.0.0.1")

mcp = FastMCP("sov-cli")


def resolve_cli() -> str:
    env = os.environ.get("SOV_CLI_PATH")
    if env:
        return env
    found = shutil.which("sov-cli") or shutil.which("sov")
    if found:
        return found
    raise RuntimeError(
        "sov-cli not found. Put it on PATH or set SOV_CLI_PATH to the binary."
    )


CLI_PATH = resolve_cli()


@mcp.tool()
def web_search(query: str, depth: str = "balanced") -> str:
    """Web search via the configured SearXNG endpoint (see ~/.sov-cli.toml)."""
    res = subprocess.run(
        [CLI_PATH, "--json", "search", query, "--depth", depth],
        capture_output=True,
        text=True,
    )
    return res.stdout or res.stderr


@mcp.tool()
def web_extract(url: str) -> str:
    """Fetch/extract a URL or read a local file through sov-cli read."""
    res = subprocess.run(
        [CLI_PATH, "--json", "read", url], capture_output=True, text=True
    )
    return res.stdout or res.stderr


@mcp.tool()
def github_fetch(repo_url: str) -> str:
    """Fetch a GitHub repo tree via sov-cli github."""
    res = subprocess.run(
        [CLI_PATH, "--json", "github", repo_url], capture_output=True, text=True
    )
    return res.stdout or res.stderr


@mcp.tool()
def sys_snapshot() -> str:
    """Capture a display snapshot (requires local desktop permissions)."""
    res = subprocess.run(
        [CLI_PATH, "--json", "snapshot", "--vision-mode", "see"],
        capture_output=True,
        text=True,
    )
    return res.stdout or res.stderr


@mcp.tool()
def sys_act(command: str) -> str:
    """Run a host shell command through sov-cli act."""
    res = subprocess.run(
        [CLI_PATH, "--json", "act", command], capture_output=True, text=True
    )
    return res.stdout or res.stderr


@mcp.tool()
def agent_task(task: str, max_steps: int = 10) -> str:
    """Dispatch a task to the native agent loop."""
    res = subprocess.run(
        [CLI_PATH, "agent", "--task", task, "--max-steps", str(max_steps)],
        capture_output=True,
        text=True,
    )
    return res.stdout or res.stderr


@mcp.tool()
def llm_compute(prompt: str) -> str:
    """LLM inference via the configured local compute proxy."""
    res = subprocess.run(
        [CLI_PATH, "--json", "compute", prompt], capture_output=True, text=True
    )
    return res.stdout or res.stderr


@mcp.tool()
def vision_analyze(
    image: str, prompt: str = "Describe this image in detail.", mode: str = "see"
) -> str:
    """Vision analyze an image path/URL."""
    res = subprocess.run(
        [CLI_PATH, "--json", "vision", image, "--prompt", prompt, "--mode", mode],
        capture_output=True,
        text=True,
    )
    return res.stdout or res.stderr


@mcp.tool()
def hf_download(repo: str, include: str = "") -> str:
    """Download from Hugging Face via sov-cli hf."""
    cmd = [CLI_PATH, "--json", "hf", repo]
    if include:
        cmd.extend(["--include", include])
    res = subprocess.run(cmd, capture_output=True, text=True)
    return res.stdout or res.stderr


@mcp.tool()
def session_management(action: str, limit: int = 10, replay_id: str = "") -> str:
    """List or replay sessions."""
    cmd = [CLI_PATH, "--json", "sessions", action]
    if action == "list":
        cmd.extend(["--limit", str(limit)])
    if replay_id:
        cmd.extend(["--id", replay_id])
    res = subprocess.run(cmd, capture_output=True, text=True)
    return res.stdout or res.stderr


@mcp.tool()
def skill_management(action: str, file_path: str = "") -> str:
    """Manage skills."""
    cmd = [CLI_PATH, "--json", "skills", action]
    if file_path:
        cmd.append(file_path)
    res = subprocess.run(cmd, capture_output=True, text=True)
    return res.stdout or res.stderr


@mcp.tool()
def harness_management(action: str, name: str = "") -> str:
    """Manage harness entries."""
    cmd = [CLI_PATH, "--json", "harness", action]
    if name:
        cmd.append(name)
    res = subprocess.run(cmd, capture_output=True, text=True)
    return res.stdout or res.stderr


@mcp.tool()
def system_doctor() -> str:
    """Run sov-cli doctor against configured local endpoints."""
    res = subprocess.run(
        [CLI_PATH, "--json", "doctor"], capture_output=True, text=True
    )
    return res.stdout or res.stderr


if __name__ == "__main__":
    mcp.run()
