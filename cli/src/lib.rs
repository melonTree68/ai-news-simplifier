mod cli;
mod config;
mod prompt;
mod shell;
mod taxonomy;

use std::io::Write;
use std::process::Command as ProcessCommand;

use anyhow::{Context, Result};
use clap::Parser;
use tempfile::Builder;

use crate::cli::{Cli, Command, ConfigName};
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
        Command::Add { article_url, sharer, lang } => {
            return add_article(&store, &article_url, &sharer, &lang);
        }
        Command::Serve { .. } | Command::Completions { .. } => {
            anyhow::bail!("command implementation is not available yet")
        }
    }

    Ok(0)
}

fn add_article(store: &ConfigStore, article_url: &str, sharer: &str, lang: &str) -> Result<u8> {
    let config = store.load()?;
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

    let command = config
        .conversion_command
        .replace("/path/to/repo", &shell::quote(&repository))
        .replace("prompt.md", &shell::quote(prompt_file.path()));
    let shell = std::env::var_os("SHELL").context("SHELL is not set")?;
    let status = ProcessCommand::new(shell)
        .args(["-lc", &command])
        .status()
        .context("failed to start conversion command")?;
    Ok(exit_code(status.code()))
}

fn exit_code(code: Option<i32>) -> u8 {
    code.and_then(|code| u8::try_from(code).ok()).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::Parser;

    use super::*;

    #[test]
    fn add_defaults_are_stable() {
        let cli = Cli::try_parse_from(["news", "add", "https://example.com/article"]).unwrap();
        match cli.command {
            Command::Add { article_url, sharer, lang } => {
                assert_eq!(article_url, "https://example.com/article");
                assert_eq!(sharer, "unknown");
                assert_eq!(lang, "cn");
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
    fn config_store_uses_supplied_location() {
        let path = PathBuf::from("/tmp/news-tests/config.toml");
        assert_eq!(ConfigStore::new(path.clone()).path(), path.as_path());
    }
}
