use std::process::ExitCode;

fn main() -> ExitCode {
    match ai_news_simplifier_cli::run() {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("Error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
