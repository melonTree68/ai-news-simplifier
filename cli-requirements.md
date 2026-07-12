# CLI Wrapper Requirements

## Basics

- The command name is `news`.
- The CLI wrapper should support command completion for Bash and Zsh.
- Use Rust to implement the CLI wrapper.

## Article conversion

```bash
news add <article-url> [--sharer <sharer>] [--lang <language>]
```

### Options

- `sharer` is optional; defaults to `unknown` if not supplied.
- `lang` is optional; defaults to `cn` if not supplied.

### Functionality

- Assemble the prompt to some place under `/tmp`.
  - Replace `{{lang}}`, `{{article-url}}`, and `{{sharer}}` with the CLI args.
  - Replace `{{categories}}` and `{{tags}}` with existing categories/subcategories and tags. See below for templates.
  <!-- TODO: determine where to get values -->
- Execute the configured conversion command, replacing `prompt.md` with the actual path to the assembled prompt and `/path/to/repo` with the configured repository path.

Template for `{{categories}}`: `None` for None, and

```markdown

- Existing Category 1
  - Corresponding Subcategory 1
  - Corresponding Subcategory 2
- Existing Category 2
  - Corresponding Subcategory 1
  - Corresponding Subcategory 2
```

otherwise. The leading blank line should not be omitted because the template is `Existing categories and subcategories: {{categories}}`.

Template for `{{tags}}`: `None` for None, and

```markdown
`tag-1`, `tag-2`, `tag-3`
```

otherwise.

## Configuration

Configurations should be stored in some local file. When run without a value for the config argument (e.g., `news cmd` or `news path`), the command prints the current config.

### Configure conversion command: `news cmd [<conversion-command>]`

`<conversion-command>` must include strings `/path/to/repo` and `prompt.md`. Default value:

```bash
codex exec -C /path/to/repo -m gpt-5.6-sol -c 'model_reasoning_effort="medium"' - < prompt.md
```

On execution, `/path/to/repo` will be replaced by the configured repository path, and `prompt.md` by the actual path to the assembled prompt.

### Configure repository path: `news path [<repo-path>]`

Stored as absolute path.

Default value: None

Accept the config argument if `_posts` and `assets` subdirectory both exist under `<repo-path>`; otherwise decline and report `Not a valid repository`.

### Reset configs: `news reset <config-name>`

Reset the config to its default value.

### List configs: `news config`

List all config values.

## Miscellaneous

### `news serve [<jekyll-argument>...]`

Execute `chruby ruby-3.4.1` and `bundle exec jekyll serve` under the configured repository path. Pass all provided CLI options and arguments to the `bundle exec jekyll serve` command, e.g., `--livereload` and `--drafts`.
