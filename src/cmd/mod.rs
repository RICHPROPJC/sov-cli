use clap::{Parser, Subcommand};
use serde_json::Value;

#[derive(Parser)]
#[command(name = "sov-cli", version = "0.1.0", about = "Universal Agent Adapter for Sovereign Matrix")]
pub struct Opts {
    #[command(subcommand)]
    pub namespace: Namespaces,

    #[arg(long, global = true, help = "Force output to strict JSON schema")]
    pub json: bool,

    #[arg(long, global = true, help = "Do not perform actual side-effects")]
    pub dry_run: bool,
}

#[derive(Subcommand)]
pub enum Namespaces {
    Web {
        #[command(subcommand)]
        action: WebCommands,
    },
    Browser {
        #[command(subcommand)]
        action: BrowserCommands,
    },
    Local {
        #[command(subcommand)]
        action: LocalCommands,
    },
    Sys {
        #[command(subcommand)]
        action: SysCommands,
    },
    Github {
        #[command(subcommand)]
        action: GithubCommands,
    },
}

#[derive(Subcommand)]
pub enum WebCommands {
    Search { 
        #[arg(long)]
        query: String 
    },
    Extract { 
        #[arg(long)]
        url: String 
    },
}

#[derive(Subcommand)]
pub enum BrowserCommands {
    Snapshot { 
        #[arg(long)]
        url: Option<String> 
    },
    Act { 
        #[arg(long)]
        action: String, 
        #[arg(long)]
        x: Option<i32>, 
        #[arg(long)]
        y: Option<i32> 
    },
}

#[derive(Subcommand)]
pub enum LocalCommands {
    Search { 
        #[arg(long)]
        keyword: String 
    },
    Read { 
        #[arg(long)]
        path: String 
    },
}

#[derive(Subcommand)]
pub enum SysCommands {
    Act { 
        #[arg(long)]
        action: String 
    },
    Status,
}

#[derive(Subcommand)]
pub enum GithubCommands {
    Fetch { 
        #[arg(long)]
        url: String 
    },
}

pub async fn dispatch(opts: Opts) -> anyhow::Result<Value> {
    match opts.namespace {
        Namespaces::Web { action } => match action {
            WebCommands::Search { query } => crate::tools::run_web_search(&query).await,
            WebCommands::Extract { url } => Ok(serde_json::json!({"url": url, "markdown": "Mock Extracted Data"})),
        },
        Namespaces::Github { action } => match action {
            GithubCommands::Fetch { url } => crate::tools::run_github_fetch(&url).await,
        },
        _ => Ok(serde_json::json!({"status": "other_namespace_placeholder"})),
    }
}
