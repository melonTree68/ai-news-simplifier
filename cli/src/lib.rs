mod cli;
mod config;

use anyhow::Result;
use clap::Parser;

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
        Command::Add { .. } | Command::Serve { .. } | Command::Completions { .. } => {
            anyhow::bail!("command implementation is not available yet")
        }
    }

    Ok(0)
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
