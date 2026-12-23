use std::process::ExitCode;

use formslot_core::{VERSION, config, mcp};
use serde_json::json;

pub fn run(args: &[String]) -> ExitCode {
    if args.len() == 1 && args[0] == "--check" {
        println!(
            "{}",
            json!({ "app": "formslot", "version": VERSION, "tools": mcp::schema::names().len(), "transports": ["stdio", "http"] })
        );
        return ExitCode::SUCCESS;
    }
    if let Some(other) = args.first() {
        eprintln!("formslot: run mcp takes only --check (got {other}); it speaks MCP over stdio");
        return ExitCode::from(2);
    }
    let data = config::data_dir();
    if !data.is_dir() {
        eprintln!(
            "formslot: the data folder {} could not be made; pass --data-dir <path> or set {} to a folder this program can write",
            data.display(),
            config::DATA_DIR_ENV
        );
        return ExitCode::FAILURE;
    }
    eprintln!("formslot mcp {VERSION}: stdio, data folder {}", data.display());
    match mcp::stdio::serve() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("formslot: {e}");
            ExitCode::FAILURE
        }
    }
}
