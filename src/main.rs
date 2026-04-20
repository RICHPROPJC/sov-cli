pub mod cmd;
pub mod schemas;
pub mod tools;

use clap::Parser;
use cmd::Opts;
use schemas::CliResponse;

#[tokio::main]
async fn main() {
    // 1. parse arguments
    let opts = Opts::parse();
    
    // 2. dispatch to specific namespaces
    let result = cmd::dispatch(opts).await;

    // 3. format output strictly
    match result {
        Ok(data) => {
            let resp = CliResponse::<serde_json::Value>::success(data);
            println!("{}", serde_json::to_string(&resp).unwrap());
        }
        Err(e) => {
            let resp = CliResponse::<()>::error(e.to_string());
            println!("{}", serde_json::to_string(&resp).unwrap());
            std::process::exit(1);
        }
    }
}
