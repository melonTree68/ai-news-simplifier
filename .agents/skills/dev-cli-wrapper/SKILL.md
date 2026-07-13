---
name: dev-cli-wrapper
description: Development knowledge for the AI News Simplifier Rust CLI wrapper. Use when adding or changing `news` commands, local configuration, prompt assembly, Jekyll taxonomy discovery, shell execution, completion generation, or CLI tests under `cli/`.
---

# Dev CLI Wrapper

## Scope

Use this skill only for development of the Rust wrapper under `cli/`. Keep runtime article acquisition, conversion, and Jekyll formatting behavior in the runtime-prefixed skills.

The crate builds the `news` binary. It is separate from the Jekyll site while operating on a configured local site repository.

## Command contract

- `news add <article-url> [--sharer <sharer>] [--lang <language>] [--cmd <conversion-command>] [--path <repo-path>]` assembles one runtime prompt and invokes Codex once. The `--cmd` and `--path` values override stored configuration only for that invocation.
- `news cmd [<conversion-command>]`, `news path [<repo-path>]`, `news reset <cmd|path>`, and `news config` manage local configuration.
- `news serve [<jekyll-argument>...]` runs the configured site's Jekyll server after selecting Ruby 3.4.1 with `chruby`.
- `news completions <bash|zsh>` writes completion source to stdout without modifying shell files.

Keep CLI text and code in English. Preserve non-zero child exit statuses.

## Configuration and execution

- Store configuration at `~/.config/news/config.toml`.
- Treat a repository path as valid only when `_posts` and `assets` are directories, then store its canonical absolute path.
- Require conversion commands to contain `/path/to/repo` and `prompt.md`.
- Validate `news add --cmd` and `--path` with the same rules as persistent setters, apply them after loading configuration, and never save the resulting runtime-only configuration.
- Embed `cli/prompt-template.md` with `include_str!`; do not depend on the process working directory for the template.
- Create assembled prompts as random temporary files under the system temporary directory and rely on scoped cleanup on every return path.
- Execute conversion and serve commands through `$SHELL -lc`. Shell-quote every substituted path and forwarded Jekyll argument. The configured conversion command itself is trusted user input.
- Before selecting Ruby for `news serve`, source `$(brew --prefix chruby)/share/chruby/chruby.sh` inside the spawned shell. Do not assume login shells load the user's interactive startup files.

## Taxonomy discovery

Read `.md` and `.markdown` files directly under `_posts` and parse their YAML front matter.

- Treat the first categories entry as the category and the second as its optional subcategory.
- Union values across posts with `BTreeMap` and `BTreeSet` so prompt output is deduplicated and lexicographically stable.
- Format non-empty categories as a leading newline followed by nested Markdown bullets; format tags as comma-separated backtick spans.
- Use `None` for empty categories or tags.
- Warn on stderr and skip a post when front matter is absent, invalid, or has an incompatible taxonomy shape.

## Maintenance workflow

1. Read `cli-requirements.md`, this skill, and the relevant source modules before changing behavior.
2. Keep argument parsing in `cli.rs`, configuration persistence in `config.rs`, prompt rendering in `prompt.rs`, shell construction in `shell.rs`, and front matter aggregation in `taxonomy.rs`; use `lib.rs` for orchestration.
3. Add focused tests beside the module whose contract changes. Cover exact prompt formatting and shell quoting because small changes there affect runtime behavior.
4. When Rust is available, run formatting, unit tests, and linting before delivery. If the user explicitly excludes Rust execution, do not install Rust or attempt a workaround; report that checks were not run.
5. Update this skill whenever CLI architecture, commands, configuration, or runtime invocation rules change.

## Common issues

### `chruby` is not found by `news serve`

`chruby` is a shell function, not a standalone executable. Users commonly initialize it in `.zshrc`, but `$SHELL -lc` does not load interactive Zsh configuration. Keep the explicit `chruby.sh` source step in the generated serve command instead of changing all CLI subprocesses to interactive shells.

### Test-only accessor triggers `dead_code`

Do not add production accessors solely to assert stored private fields in tests. Test configuration behavior through load/save round trips; otherwise the library build reports the accessor as unused even when test builds call it.
