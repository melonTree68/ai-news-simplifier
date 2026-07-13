mod cli;
mod config;
mod prompt;
mod shell;
mod taxonomy;

use std::io::Write;
use std::process::Command as ProcessCommand;

use anyhow::{Context, Result};
use clap::{CommandFactory, Parser};
use clap_complete::{Shell, generate};
use tempfile::Builder;

use crate::cli::{Cli, Command, CompletionShell, ConfigName};
use crate::config::ConfigStore;

pub fn run() -> Result<u8> {
    run_with(Cli::parse(), ConfigStore::from_home()?)
}

fn run_with(cli: Cli, store: ConfigStore) -> Result<u8> {
    match cli.command {
        Command::Cmd { conversion_command } => {
            if let Some(command) = conversion_command {
                config::validate_conversion_command(&command)?;
                let mut config = store.load()?;
                config.conversion_command = command;
                store.save(&config)?;
            } else {
                println!("{}", store.load()?.conversion_command);
            }
        }
        Command::Path { repo_path } => {
            if let Some(path) = repo_path {
                let path = config::validate_repository(&path)?;
                let mut config = store.load()?;
                config.repository_path = Some(path);
                store.save(&config)?;
            } else {
                println!("{}", config::display_path(store.load()?.repository_path.as_deref()));
            }
        }
        Command::Reset { config_name } => {
            let mut config = store.load()?;
            match config_name {
                ConfigName::Cmd => config.conversion_command = config::DEFAULT_CONVERSION_COMMAND.into(),
                ConfigName::Path => config.repository_path = None,
            }
            store.save(&config)?;
        }
        Command::Config => {
            let config = store.load()?;
            println!("path: {}", config::display_path(config.repository_path.as_deref()));
            println!("cmd: {}", config.conversion_command);
        }
        Command::Add {
            article_url,
            sharer,
            lang,
            conversion_command,
            repository_path,
        } => {
            return add_article(
                &store,
                &article_url,
                &sharer,
                &lang,
                conversion_command,
                repository_path,
            );
        }
        Command::Serve { jekyll_arguments } => {
            return serve(&store, &jekyll_arguments);
        }
        Command::Completions { shell } => {
            print_completions(shell);
        }
    }

    Ok(0)
}

fn add_article(
    store: &ConfigStore,
    article_url: &str,
    sharer: &str,
    lang: &str,
    conversion_command: Option<String>,
    repository_path: Option<std::path::PathBuf>,
) -> Result<u8> {
    let mut config = store.load()?;
    config.apply_runtime_overrides(conversion_command, repository_path)?;
    let repository = config.repository_path.context("repository path is not configured")?;
    let (taxonomy, warnings) = taxonomy::collect(&repository.join("_posts"))?;
    for warning in warnings {
        eprintln!("Warning: skipping post: {warning}");
    }

    let assembled = prompt::assemble(
        lang,
        article_url,
        sharer,
        &taxonomy.categories_prompt(),
        &taxonomy.tags_prompt(),
    );
    let mut prompt_file = Builder::new()
        .prefix("news-prompt-")
        .suffix(".md")
        .tempfile_in(std::env::temp_dir())
        .context("failed to create temporary prompt")?;
    prompt_file.write_all(assembled.as_bytes()).context("failed to write temporary prompt")?;
    prompt_file.flush().context("failed to flush temporary prompt")?;

    let command = shell::conversion_command(&config.conversion_command, &repository, prompt_file.path());
    let status = run_shell(&command, None)?;
    Ok(exit_code(status.code()))
}

fn serve(store: &ConfigStore, arguments: &[String]) -> Result<u8> {
    let config = store.load()?;
    let repository = config.repository_path.context("repository path is not configured")?;
    let command = shell::serve_command(arguments);
    let status = run_shell(&command, Some(&repository))?;
    Ok(exit_code(status.code()))
}

fn run_shell(command: &str, current_dir: Option<&std::path::Path>) -> Result<std::process::ExitStatus> {
    let shell = std::env::var_os("SHELL").context("SHELL is not set")?;
    let mut process = ProcessCommand::new(shell);
    process.args(["-lc", command]);
    if let Some(current_dir) = current_dir {
        process.current_dir(current_dir);
    }
    process.status().context("failed to start shell command")
}

fn print_completions(shell: CompletionShell) {
    write_completions(shell, &mut std::io::stdout());
}

fn write_completions(shell: CompletionShell, writer: &mut dyn Write) {
    let shell = match shell {
        CompletionShell::Bash => Shell::Bash,
        CompletionShell::Zsh => Shell::Zsh,
    };
    generate(shell, &mut Cli::command(), "news", writer);
}

fn exit_code(code: Option<i32>) -> u8 {
    code.and_then(|code| u8::try_from(code).ok()).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[test]
    fn add_defaults_are_stable() {
        let cli = Cli::try_parse_from(["news", "add", "https://example.com/article"]).unwrap();
        match cli.command {
            Command::Add {
                article_url,
                sharer,
                lang,
                conversion_command,
                repository_path,
            } => {
                assert_eq!(article_url, "https://example.com/article");
                assert_eq!(sharer, "unknown");
                assert_eq!(lang, "cn");
                assert!(conversion_command.is_none());
                assert!(repository_path.is_none());
            }
            _ => panic!("expected add command"),
        }
    }

    #[test]
    fn add_accepts_runtime_config_overrides() {
        let cli = Cli::try_parse_from([
            "news",
            "add",
            "https://example.com/article",
            "--cmd",
            "tool -C /path/to/repo < prompt.md",
            "--path",
            "/tmp/site",
        ])
        .unwrap();
        match cli.command {
            Command::Add {
                conversion_command,
                repository_path,
                ..
            } => {
                assert_eq!(conversion_command.as_deref(), Some("tool -C /path/to/repo < prompt.md"));
                assert_eq!(repository_path.as_deref(), Some(std::path::Path::new("/tmp/site")));
            }
            _ => panic!("expected add command"),
        }
    }

    #[test]
    fn serve_preserves_trailing_arguments() {
        let cli = Cli::try_parse_from(["news", "serve", "--livereload", "--drafts"]).unwrap();
        match cli.command {
            Command::Serve { jekyll_arguments } => {
                assert_eq!(jekyll_arguments, ["--livereload", "--drafts"]);
            }
            _ => panic!("expected serve command"),
        }
    }

    #[test]
    fn generates_bash_and_zsh_completions() {
        for shell in [CompletionShell::Bash, CompletionShell::Zsh] {
            let mut output = Vec::new();
            write_completions(shell, &mut output);
            let output = String::from_utf8(output).unwrap();
            assert!(output.contains("news"));
            assert!(output.contains("completions"));
        }
    }
}
