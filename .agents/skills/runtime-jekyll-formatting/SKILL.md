---
name: runtime-jekyll-formatting
description: Format converted article content and metadata as the third runtime stage into a Jekyll Chirpy-compatible post. Use after runtime-article-acquisition and runtime-content-conversion to normalize final front matter, filenames, retained media paths, and Chirpy syntax, then write the finished post into `_posts`..
---

# Runtime Jekyll Formatting

## Scope

Use this skill only for the third formatting stage. Work with the converted content and metadata, retained media, and acquisition intermediate path. Do not reacquire, translate, summarize further, or reinterpret the article except where formatting requires a small mechanical adjustment.

The expected runtime order is:

1. The acquisition skill writes a faithful intermediate post and localizes useful media.
2. The conversion skill determines the plain readable article, semantic metadata, and retained media.
3. This skill validates, normalizes, and writes the final Chirpy-compatible post.

## Chirpy references

The `references/` directory contains the official Chirpy sample posts used as syntax references:

- `references/2019-08-08-write-a-new-post.md`: front matter, naming, categories/tags, dates, media, Liquid, and post options.
- `references/2019-08-08-text-and-typography.md`: prompts, filepath attributes, code block attributes, math, Mermaid, images, and embeds.

Read them when applying a Chirpy feature that is not already familiar or when checking exact Kramdown attribute syntax.

## Output contract

Create exactly one final Markdown post in `_posts`, unless explicitly instructed otherwise. The acquisition intermediate already present in `_posts` is a disposable input, not an additional final post.

- Filename: `_posts/YYYY-MM-DD-english-ascii-kebab-slug.md`.
- Use the runtime processing date in `Asia/Shanghai` for the filename prefix, regardless of the original article publication date.
- Build the slug from the title as English ASCII kebab-case. Translate or transliterate only for the slug; do not alter the title or body language.
- If the filename already exists, append `-2`, then `-3`, and continue until the filename is free. When the article has retained local media, also require the target media directory name to be free, except when it is the acquisition stage's current temporary media directory for this article.
- Front matter `date`: convert the original article publication timestamp to UTC+8. If unavailable, use the current `Asia/Shanghai` timestamp.
- Required front matter fields: `title`, `date`, `description`, `categories`, `tags`, `source_url`, `sharer`.
- After the final post and media references pass all safety checks, delete the acquisition intermediate file identified by `acquisition_intermediate: true`. Never delete it before successful final validation.
- On success, report only the absolute path of the created post.

## Front matter rules

Use YAML front matter at the top of the file.

```yaml
---
title: "Article title"
date: 2026-07-09 10:30:00 +0800
description: "One concise description."
categories: [Quantum Science]
tags: [openai, inference, regulation]
source_url: "https://example.com/article"
sharer: "Person or channel that shared the news"
render_with_liquid: false
---
```

Normalize fields mechanically:

- Quote strings when punctuation, colons, brackets, hash signs, or non-trivial escaping could confuse YAML.
- Keep `categories` to one or two entries. Preserve an existing project taxonomy label unchanged; use title case for a new category or subcategory.
- Normalize every tag to a lowercase ASCII-friendly slug; deduplicate; keep them short.
- Preserve the conversion skill's semantic choices. Only fix casing, duplicates, invalid YAML, and Chirpy constraints.
- Add optional fields only when needed by the content:
  - `math: true` for MathJax equations.
  - `mermaid: true` for Mermaid code fences.
  - `image:` only when an explicit preview image is supplied.
  - `pin`, `toc`, `comments`, `media_subpath`, `author`, or `authors` only when explicitly requested or required.

## Chirpy-specific Markdown adjustments

Apply Chirpy extensions only when they improve fidelity or are required by the provided content. Do not decorate ordinary articles with unnecessary theme features.

Use ASCII parentheses `(...)` throughout the post; replace all full-width Chinese parentheses `（...）`.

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

### Tables

Keep tables within the post column width. If a table would significantly overflow, present the information as lists, subsections, or another narrower structure instead.

### Images and media

Use only resources retained during the conversion stage or already present in the project. Do not download, invent, or choose additional media assets.

For retained local media under `assets/posts/<post-name>/{images,audio,video}`:

1. Determine the final unique post slug, including any `-2`, `-3`, or later collision suffix. Treat the current acquisition media directory as owned input, not as a collision.
2. Rename the temporary `<post-name>` directory to `assets/posts/<final-slug>` only when the names differ.
3. Rewrite every affected local media reference in the article to the renamed directory before writing the post.

- If an image is a screenshot of a simple table that can clearly be reproduced in Markdown, replace it with a Markdown table, adjust it when useful, and delete the image.
- If an image is a screenshot of a mathematical formula, replace it with typeset math and delete the image.

- Add dimensions when known to reduce layout shift:

  ```markdown
  ![Alt text](/assets/img/example.png){: width="700" height="400" }
  ```

- Put an italic caption on the line immediately after every centered/default image. Do not mention source provenance such as `图片/视频来自原文章` or `原文对...` in captions.
- For positioned images, use `.normal`, `.left`, or `.right`; do not add a caption to positioned images.
- Use `.light`, `.dark`, `.shadow`, or preview `image:` front matter only when the required resources and metadata are explicitly available.
- Deliberately control width and height for raw HTML `<video>` elements. For example, use `style="max-width: 100%; height: auto;"` when needed to prevent overflow beyond the post column.
- Use Chirpy Liquid embeds only for retained videos/audio where the exact supported ID is provided.

### Math and Mermaid

- Follow the math delimiter requirements in `references/2019-08-08-text-and-typography.md` exactly. Replace unsupported `\(...\)` and `\[...\]` delimiters before writing.
- Convert bare Unicode math symbols and mathematical expressions in inline code to properly typeset math.
- Adjust mathematical layout for readability, including choosing appropriately between slash and fraction forms such as `x / y` and `\frac{x}{y}`.
- If the body contains MathJax display or equation syntax, set `math: true`.
- If the body contains a `mermaid` fenced code block, set `mermaid: true`.
- Preserve mathematical meaning and diagrams while normalizing delimiters, required fencing/front matter, and mathematical layout.

### Liquid handling

Default to `render_with_liquid: false` for ordinary article content. This prevents accidental Liquid interpretation of braces in copied technical text.

If the post must use Chirpy Liquid includes, such as video/audio embeds:

1. Omit `render_with_liquid: false` or set `render_with_liquid: true`.
2. Escape unrelated literal Liquid-looking content with raw/endraw blocks.
3. Keep the include minimal and based only on exact provided media identifiers.

## Final checklist

After creating the file, verify each of the following requirements very carefully before finishing the task. If a check fails, try to amend it. If a failed check cannot be repaired mechanically, stop without writing and report the missing requirement.

- The post has valid front matter with all required fields.
- The filename is unique under `_posts`.
- Any retained-media directory uses the final unique post slug, and every affected local reference points to the renamed location.
- Every retained external resource is necessary to illustrate technical content or is a project demo.
- Every centered/default image has a caption without source-provenance wording.
- No Markdown-reproducible table or mathematical formula remains as an image.
- No table significantly exceeds the post column width.
- The post contains no `不是...而是...` constructions or equivalent contrastive reframing.
- The post contains no subjective commentary or judgment of your own.
- Spaces are inserted between Chinese and English text.
- The post contains only ASCII parentheses and quotation marks.
- The post contains only supported math delimiters. `\(...\)` and `\[...\]` are unsupported; use search commands to search for them.
- All mathematical content is typeset as math, with no bare Unicode math symbols or mathematical expressions in inline code.
- Categories and tags are normalized.
- Liquid is disabled unless a real Chirpy Liquid include is required.
