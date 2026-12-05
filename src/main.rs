use clap::Parser;
use serde::Serialize;
use std::process::ExitCode;
use writer_md::cli::{Cli, run};

#[derive(Serialize)]
struct ErrorPayload<'a> {
    error: &'a str,
    message: String,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let as_json = cli.json;

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            if as_json {
                let payload = ErrorPayload {
                    error: err.code(),
                    message: err.to_string(),
                };
                eprintln!("{}", serde_json::to_string_pretty(&payload).unwrap());
            } else {
                eprintln!("Error [{}]: {err}", err.code());
            }
            ExitCode::FAILURE
        }
    }
}
