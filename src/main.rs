mod engine;
mod psbt;
mod rbf;
mod report;
mod script;
mod selector;
mod server;
mod types;
mod warnings;

use std::{env, fs, path::Path};
use types::ErrorReport;

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().collect();

    // web mode
    if args.len() >= 2 && args[1] == "--serve" {
        let port: u16 = args
            .windows(2)
            .find(|w| w[0] == "--port")
            .and_then(|w| w[1].parse().ok())
            .unwrap_or(3000);
        server::run_server(port).await;
        return;
    }

    // cli mode
    if args.len() < 3 {
        let err = ErrorReport::new(
            "INVALID_ARGS",
            "Usage: coin-smith <fixture.json> <output.json>",
        );
        eprintln!("{}", serde_json::to_string_pretty(&err).unwrap());
        std::process::exit(1);
    }

    let fixture_path = &args[1];
    let output_path = &args[2];

    // make sure output dir is there
    if let Some(parent) = Path::new(output_path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }

    // load fixture
    let fixture_str = match fs::read_to_string(fixture_path) {
        Ok(s) => s,
        Err(e) => {
            let err = ErrorReport::new(
                "FILE_NOT_FOUND",
                &format!("Cannot read {}: {}", fixture_path, e),
            );
            let _ = fs::write(output_path, serde_json::to_string_pretty(&err).unwrap());
            std::process::exit(1);
        }
    };

    let fixture = match serde_json::from_str(&fixture_str) {
        Ok(f) => f,
        Err(e) => {
            let err =
                ErrorReport::new("PARSE_ERROR", &format!("Invalid fixture JSON: {}", e));
            let _ = fs::write(output_path, serde_json::to_string_pretty(&err).unwrap());
            std::process::exit(1);
        }
    };

    // build and write
    match report::build_report(&fixture) {
        Ok(json) => {
            fs::write(output_path, json).expect("Failed to write output file");
            std::process::exit(0);
        }
        Err(err) => {
            let _ = fs::write(
                output_path,
                serde_json::to_string_pretty(&err).unwrap(),
            );
            std::process::exit(1);
        }
    }
}
