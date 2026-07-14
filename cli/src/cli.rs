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
        #[arg(long)]
        sharer: Option<String>,
        #[arg(long)]
        lang: Option<String>,
        #[arg(long = "cmd", value_name = "CONVERSION_COMMAND")]
        conversion_command: Option<String>,
        #[arg(long = "path", value_name = "REPO_PATH")]
        repository_path: Option<PathBuf>,
        #[arg(short = 'p', long)]
        prompt: bool,
        #[arg(short = 'v', long)]
        verbose: bool,
    },
    Reset {
        config_name: ConfigName,
    },
    Config {
        #[command(subcommand)]
        command: Option<ConfigCommand>,
    },
    Serve {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        jekyll_arguments: Vec<String>,
    },
    Completions {
        shell: CompletionShell,
    },
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    Cmd {
        conversion_command: Option<String>,
    },
    Path {
        repo_path: Option<PathBuf>,
    },
    Lang {
        language: Option<String>,
    },
    Sharer {
        sharer: Option<String>,
    },
    Editor {
        editor: Option<String>,
    },
}

#[derive(Clone, Debug, ValueEnum)]
pub enum ConfigName {
    Cmd,
    Path,
    Lang,
    Sharer,
    Editor,
}

#[derive(Clone, Copy, Debug, ValueEnum)]
pub enum CompletionShell {
    Bash,
    Zsh,
}
