mod cli;
mod config;
mod prompt;
mod shell;
mod taxonomy;

use std::fs;
use std::io::{Seek, SeekFrom, Write};
use std::process::{Command as ProcessCommand, Stdio};

use anyhow::{Context, Result};
use clap::{CommandFactory, Parser};
use clap_complete::{Shell, generate};
use tempfile::Builder;

use crate::cli::{Cli, Command, CompletionShell, ConfigCommand, ConfigName};
use crate::config::ConfigStore;

struct AddRequest {
    article_url: String,
    sharer: Option<String>,
    lang: Option<String>,
    conversion_command: Option<String>,
    repository_path: Option<std::path::PathBuf>,
    edit_prompt: bool,
    verbose: bool,
}

pub fn run() -> Result<u8> {
    run_with(Cli::parse(), ConfigStore::from_home()?)
}

fn run_with(cli: Cli, store: ConfigStore) -> Result<u8> {
    match cli.command {
        Command::Reset { config_name } => {
            let mut config = store.load()?;
            match config_name {
                ConfigName::Cmd => config.conversion_command = config::DEFAULT_CONVERSION_COMMAND.into(),
                ConfigName::Path => config.repository_path = None,
                ConfigName::Lang => config.lang = "cn".into(),
                ConfigName::Sharer => config.sharer = "unknown".into(),
                ConfigName::Editor => config.editor = "vi".into(),
            }
            store.save(&config)?;
        }
        Command::Config { command } => {
            manage_config(&store, command)?;
        }
        Command::Add {
            article_url,
            sharer,
            lang,
            conversion_command,
            repository_path,
            prompt,
            verbose,
        } => {
            return add_article(&store, AddRequest {
                article_url,
                sharer,
                lang,
                conversion_command,
                repository_path,
                edit_prompt: prompt,
                verbose,
            });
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

fn add_article(store: &ConfigStore, request: AddRequest) -> Result<u8> {
    let AddRequest {
        article_url,
        sharer,
        lang,
        conversion_command,
        repository_path,
        edit_prompt,
        verbose,
    } = request;
    let mut config = store.load()?;
    config.apply_runtime_overrides(conversion_command, repository_path, lang, sharer)?;
    let repository = config.repository_path.context("repository path is not configured")?;
    let (taxonomy, warnings) = taxonomy::collect(&repository.join("_posts"))?;
    for warning in warnings {
        eprintln!("Warning: skipping post: {warning}");
    }

    let categories = taxonomy.categories_prompt();
    let tags = taxonomy.tags_prompt();
    let mut prompt_file = Builder::new()
        .prefix("news-prompt-")
        .suffix(".md")
        .tempfile_in(std::env::temp_dir())
        .context("failed to create temporary prompt")?;

    let assembled = if edit_prompt {
        let editable = prompt::editable(&config.lang, &article_url, &config.sharer, &categories, &tags);
        prompt_file.write_all(editable.as_bytes()).context("failed to write editable prompt")?;
        prompt_file.flush().context("failed to flush editable prompt")?;
        edit_file(prompt_file.path(), &config.editor)?;
        let edited = fs::read_to_string(prompt_file.path()).context("failed to read edited prompt")?;
        prompt::assemble_edited(
            &edited,
            &config.lang,
            &article_url,
            &config.sharer,
            &categories,
            &tags,
        )
    } else {
        prompt::assemble(&config.lang, &article_url, &config.sharer, &categories, &tags)
    };

    prompt_file.as_file_mut().set_len(0).context("failed to clear temporary prompt")?;
    prompt_file.seek(SeekFrom::Start(0)).context("failed to rewind temporary prompt")?;
    prompt_file.write_all(assembled.as_bytes()).context("failed to write temporary prompt")?;
    prompt_file.flush().context("failed to flush temporary prompt")?;

    let command = shell::conversion_command(&config.conversion_command, &repository, prompt_file.path());
    let status = run_shell(&command, None, verbose)?;
    Ok(exit_code(status.code()))
}

fn serve(store: &ConfigStore, arguments: &[String]) -> Result<u8> {
    let config = store.load()?;
    let repository = config.repository_path.context("repository path is not configured")?;
    let command = shell::serve_command(arguments);
    let status = run_shell(&command, Some(&repository), true)?;
    Ok(exit_code(status.code()))
}

fn manage_config(store: &ConfigStore, command: Option<ConfigCommand>) -> Result<()> {
    match command {
        None => {
            let config = store.load()?;
            println!("path: {}", config::display_path(config.repository_path.as_deref()));
            println!("cmd: {}", config.conversion_command);
            println!("lang: {}", config.lang);
            println!("sharer: {}", config.sharer);
            println!("editor: {}", config.editor);
        }
        Some(ConfigCommand::Cmd { conversion_command }) => {
            if let Some(command) = conversion_command {
                config::validate_conversion_command(&command)?;
                let mut config = store.load()?;
                config.conversion_command = command;
                store.save(&config)?;
            } else {
                println!("{}", store.load()?.conversion_command);
            }
        }
        Some(ConfigCommand::Path { repo_path }) => {
            if let Some(path) = repo_path {
                let path = config::validate_repository(&path)?;
                let mut config = store.load()?;
                config.repository_path = Some(path);
                store.save(&config)?;
            } else {
                println!("{}", config::display_path(store.load()?.repository_path.as_deref()));
            }
        }
        Some(ConfigCommand::Lang { language }) => {
            if let Some(language) = language {
                let mut config = store.load()?;
                config.lang = language;
                store.save(&config)?;
            } else {
                println!("{}", store.load()?.lang);
            }
        }
        Some(ConfigCommand::Sharer { sharer }) => {
            if let Some(sharer) = sharer {
                let mut config = store.load()?;
                config.sharer = sharer;
                store.save(&config)?;
            } else {
                println!("{}", store.load()?.sharer);
            }
        }
        Some(ConfigCommand::Editor { editor }) => {
            if let Some(editor) = editor {
                anyhow::ensure!(!editor.trim().is_empty(), "editor must not be empty");
                let mut config = store.load()?;
                config.editor = editor;
                store.save(&config)?;
            } else {
                println!("{}", store.load()?.editor);
            }
        }
    }
    Ok(())
}

fn edit_file(path: &std::path::Path, editor: &str) -> Result<()> {
    anyhow::ensure!(!editor.is_empty(), "terminal editor is not configured");
    let command = format!("{editor} {}", shell::quote(path));
    let status = run_shell(&command, None, true)?;
    ensure_success(status, "prompt editor")
}

fn ensure_success(status: std::process::ExitStatus, command: &str) -> Result<()> {
    anyhow::ensure!(status.success(), "{command} exited with status {status}");
    Ok(())
}

fn run_shell(
    command: &str,
    current_dir: Option<&std::path::Path>,
    visible_output: bool,
) -> Result<std::process::ExitStatus> {
    let shell = std::env::var_os("SHELL").context("SHELL is not set")?;
    let mut process = ProcessCommand::new(shell);
    process.args(["-lc", command]);
    if let Some(current_dir) = current_dir {
        process.current_dir(current_dir);
    }
    if !visible_output {
        process.stdout(Stdio::null()).stderr(Stdio::null());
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
                prompt,
                verbose,
            } => {
                assert_eq!(article_url, "https://example.com/article");
                assert!(sharer.is_none());
                assert!(lang.is_none());
                assert!(conversion_command.is_none());
                assert!(repository_path.is_none());
                assert!(!prompt);
                assert!(!verbose);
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
            "--lang",
            "en",
            "--sharer",
            "Alice",
            "-p",
            "-v",
        ])
        .unwrap();
        match cli.command {
            Command::Add {
                conversion_command,
                repository_path,
                lang,
                sharer,
                prompt,
                verbose,
                ..
            } => {
                assert_eq!(conversion_command.as_deref(), Some("tool -C /path/to/repo < prompt.md"));
                assert_eq!(repository_path.as_deref(), Some(std::path::Path::new("/tmp/site")));
                assert_eq!(lang.as_deref(), Some("en"));
                assert_eq!(sharer.as_deref(), Some("Alice"));
                assert!(prompt);
                assert!(verbose);
            }
            _ => panic!("expected add command"),
        }
    }

    #[test]
    fn config_values_are_nested_subcommands() {
        let cli = Cli::try_parse_from(["news", "config", "editor", "nvim -f"]).unwrap();
        match cli.command {
            Command::Config {
                command: Some(ConfigCommand::Editor { editor }),
            } => assert_eq!(editor.as_deref(), Some("nvim -f")),
            _ => panic!("expected config editor command"),
        }

        assert!(Cli::try_parse_from(["news", "editor", "nvim"]).is_err());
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
