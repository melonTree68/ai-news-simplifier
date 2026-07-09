---
name: runtime-jekyll-formatting
description: Format already-prepared article content and metadata into a Jekyll Chirpy-compatible post. Use during runtime after a separate conversion skill has produced the readable article body, title, description, categories, tags, source URL, publication date, and any explicitly retained media; this skill normalizes front matter, Chirpy-specific Markdown extensions, filenames, Liquid handling, and writes the finished post into `_posts`.
---

# Runtime Jekyll Formatting

## Scope

Use this skill only for the formatting stage. Assume another runtime skill has already decided the article content, title, description, categories, tags, and language. Do not translate, summarize further, or reinterpret the article except where formatting requires a small mechanical adjustment.

The expected runtime order inside a single Codex invocation is:

1. The conversion skill prepares a plain readable article and semantic metadata.
2. This skill validates, normalizes, and encodes that result as a Chirpy-compatible Jekyll post.
3. The agent writes the final file directly under `_posts`.

If the prepared article is missing required information and no safe fallback exists, do not write a partial post.

## Chirpy references

The `references/` directory contains the official Chirpy sample posts used as syntax references:

- `references/2019-08-08-write-a-new-post.md`: front matter, naming, categories/tags, dates, media, Liquid, and post options.
- `references/2019-08-08-text-and-typography.md`: prompts, filepath attributes, code block attributes, math, Mermaid, images, and embeds.

Read them when applying a Chirpy feature that is not already familiar or when checking exact Kramdown attribute syntax.

## Output contract

Create exactly one Markdown post in `_posts`, unless explicitly instructed otherwise.

- Filename: `_posts/YYYY-MM-DD-english-ascii-kebab-slug.md`.
- Use the conversion date in the filename prefix.
- Build the slug from the title as English ASCII kebab-case. Translate or transliterate only for the slug; do not alter the title or body language.
- If the filename already exists, append `-2`, then `-3`, and continue until the filename is free.
- Front matter `date`: use the original article publication timestamp with timezone. If unavailable, use the current `Asia/Shanghai` timestamp.
- Required front matter fields: `title`, `date`, `description`, `categories`, `tags`, `source_url`.
- Body: include a readable source link near the end, typically:

  ```markdown
  ---

  Source: [Original article](https://example.com/article)
  ```

- On success, report only the absolute path of the created post.

## Front matter rules

Use YAML front matter at the top of the file.

```yaml
---
title: "Article title"
date: 2026-07-09 10:30:00 +0800
description: "One concise description."
categories: [AI, News]
tags: [openai, inference, regulation]
source_url: "https://example.com/article"
render_with_liquid: false
---
```

Normalize fields mechanically:

- Quote strings when punctuation, colons, brackets, hash signs, or non-trivial escaping could confuse YAML.
- Keep `categories` to one or two entries. Use title case or stable project taxonomy labels.
- Normalize `tags` to lowercase ASCII-friendly slugs where possible; deduplicate; keep them short.
- Preserve the conversion skill's semantic choices. Only fix casing, duplicates, invalid YAML, and Chirpy constraints.
- Add optional fields only when needed by the content:
  - `math: true` for MathJax equations.
  - `mermaid: true` for Mermaid code fences.
  - `image:` only when an explicit preview image is supplied.
  - `pin`, `toc`, `comments`, `media_subpath`, `author`, or `authors` only when explicitly requested or required.

## Chirpy-specific Markdown adjustments

Apply Chirpy extensions only when they improve fidelity or are required by the provided content. Do not decorate ordinary articles with unnecessary theme features.

### Prompt blocks

Use Chirpy prompt classes for callouts that the conversion skill has clearly marked as notes, tips, warnings, or risks:

```markdown
> Important warning text.
{: .prompt-warning }
```

Available classes: `.prompt-tip`, `.prompt-info`, `.prompt-warning`, `.prompt-danger`.

### File paths

For inline file paths that should receive Chirpy styling, add the filepath attribute:

```markdown
`_posts/2026-07-09-example.md`{: .filepath}
```

Use this for literal paths, not ordinary inline code.

### Code blocks

Prefer fenced code blocks. Add Chirpy attributes only when useful:

```markdown
```yaml
title: Example
```
{: file="_config.yml" }
```

- Use `{: .nolineno }` when line numbers would add noise.
- Use `{: file="path" }` when a filename is part of the meaning.
- Do not use Jekyll `{% highlight %}` blocks.

### Images and media

Use only resources already provided by the conversion stage or already present in the project. Do not download, invent, or guess media assets.

- Add dimensions when known to reduce layout shift:

  ```markdown
  ![Alt text](/assets/img/example.png){: width="700" height="400" }
  ```

- Put an italic caption on the line immediately after a centered/default image when a caption is provided.
- For positioned images, use `.normal`, `.left`, or `.right`; do not add a caption to positioned images.
- Use `.light`, `.dark`, `.shadow`, or preview `image:` front matter only when the required resources and metadata are explicitly available.
- Use Chirpy Liquid embeds only for retained videos/audio where the exact supported ID is provided.

### Math and Mermaid

- If the body contains MathJax display or equation syntax, set `math: true`.
- If the body contains a `mermaid` fenced code block, set `mermaid: true`.
- Keep math and diagrams exactly as prepared by the conversion stage except for required fencing/front matter.

### Liquid handling

Default to `render_with_liquid: false` for ordinary article content. This prevents accidental Liquid interpretation of braces in copied technical text.

If the post must use Chirpy Liquid includes, such as video/audio embeds:

1. Omit `render_with_liquid: false` or set `render_with_liquid: true`.
2. Escape unrelated literal Liquid-looking content with raw/endraw blocks.
3. Keep the include minimal and based only on exact provided media identifiers.

## Safety checks before writing

Before creating the file, verify:

- The post has valid front matter with all required fields.
- The filename is unique under `_posts`.
- The body has a source link.
- Categories and tags are normalized.
- Liquid is disabled unless a real Chirpy Liquid include is required.
- Optional Chirpy feature flags match the body content.

If a check fails and cannot be repaired mechanically, stop without writing and report the missing requirement.
