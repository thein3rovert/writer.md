use clap::Parser;
use serde::Serialize;
use std::process::ExitCode;
use writer_md::cli::{Cli, run};
use writer_md::error::WriterError;
use writer_md::linter::LintReport;

#[derive(Serialize)]
struct ErrorPayload<'a> {
    error: &'a str,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    reports: Option<&'a [LintReport]>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let as_json = cli.json;

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            if as_json {
                let reports = match &err {
                    WriterError::LintFailed { reports, .. } => Some(reports.as_slice()),
                    _ => None,
                };
                let payload = ErrorPayload {
                    error: err.code(),
                    message: err.to_string(),
                    reports,
                };
                eprintln!("{}", serde_json::to_string_pretty(&payload).unwrap());
            } else {
                eprintln!("Error [{}]: {err}", err.code());
                if let WriterError::LintFailed { reports, .. } = &err {
                    for report in reports {
                        for diag in &report.diagnostics {
                            eprintln!(
                                "  {}:{} [{}] ({}) {}",
                                diag.file,
                                diag.line,
                                diag.severity.as_str(),
                                diag.rule,
                                diag.message
                            );
                            eprintln!("    hint: {}", diag.hint);
                        }
                    }
                }
            }
            ExitCode::FAILURE
        }
    }
}
