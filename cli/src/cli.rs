use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

#[derive(Debug, Parser)]
#[command(name = "news", version, about = "Simplify AI news for a local Jekyll site")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Add {
        article_url: String,
        #[arg(long, default_value = "unknown")]
        sharer: String,
        #[arg(long, default_value = "cn")]
        lang: String,
        #[arg(long = "cmd", value_name = "CONVERSION_COMMAND")]
        conversion_command: Option<String>,
        #[arg(long = "path", value_name = "REPO_PATH")]
        repository_path: Option<PathBuf>,
    },
    Cmd {
        conversion_command: Option<String>,
    },
    Path {
        repo_path: Option<PathBuf>,
    },
    Reset {
        config_name: ConfigName,
    },
    Config,
    Serve {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        jekyll_arguments: Vec<String>,
    },
    Completions {
        shell: CompletionShell,
    },
}

#[derive(Clone, Debug, ValueEnum)]
pub enum ConfigName {
    Cmd,
    Path,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CompletionShell {
    Bash,
    Zsh,
}
