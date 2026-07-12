---
name: dev-workflow
description: Project-local development workflow for the AI news simplifier. Use during development to understand the intended CLI-plus-local-Web-UI product shape, module boundaries, Codex runtime integration, article processing flow, metadata responsibilities, local Jekyll/Chirpy site output, and statistics features; do not use this skill for runtime article acquisition, conversion, or Jekyll formatting details.
---

# Dev Workflow

## Scope

Use this skill only in development. It records the current product direction and collaboration boundaries for this project. Runtime agents should ignore it.

Do not put runtime rules here. Keep runtime-specific instructions in runtime-prefixed skills.

## Product shape

The project is a CLI tool with a locally deployed Web UI.

The tool accepts a link to an AI news article and produces a plain, readable Markdown-like article suitable for the local Jekyll/Chirpy site. The Web UI is the local operator interface for submitting links, browsing generated articles, and viewing topic statistics.

## Core workflow

1. The user enters an AI news article URL in the local Web UI or CLI.
2. The CLI invokes Codex non-interactively exactly once per article.
3. Within that single run/task, the Codex prompt composes three independent runtime skills in order:
   - article acquisition writes a faithful intermediate post and localizes source media;
   - content conversion decides the plain readable article and semantic metadata;
   - Jekyll formatting writes the Chirpy-compatible final post.
4. The acquisition intermediate under `_posts` is the explicit handoff to later stages and is deleted after the final post succeeds.
5. The runtime output is written into the local Jekyll/Chirpy website, normally under `_posts`.
6. The Web UI shows generated articles and aggregate statistics.

## Module boundaries

Keep these responsibilities separated:

- Acquisition: fetch the source, write the faithful intermediate, and localize source media.
- Conversion: simplify the acquired article, choose semantic metadata, and remove discarded media.
- Formatting: encode conversion decisions as a valid Jekyll/Chirpy post and remove the intermediate after success.
- Storage: persist posts and any indexing/statistics data needed by the UI.
- Web UI: provide local input, review, browsing, and statistics views.
- Statistics: compute frequent topics, keywords, tags, categories, sources, and related summaries from generated articles and stored metadata.

The acquisition, conversion, and formatting runtime skills are logically decoupled, even though used in the same non-interactive Codex invocation.

The Rust CLI wrapper is maintained under `cli/`. Use `dev-cli-wrapper` for its command contracts, configuration, prompt assembly, taxonomy discovery, shell execution, and testing workflow; keep this skill focused on product-level boundaries.

## Development guidance

- Prefer project-local skills under `.agents/skills` for durable project knowledge.
- Use `dev-` prefixed skills for development-only workflows.
- Use `runtime-` prefixed skills for instructions consumed by runtime Codex agents.
- Do not maintain generic `project-progress` or `project-story` skills for this project.
- Keep code, skills, CLI text, and UI-facing implementation strings in English unless a user-facing product requirement says otherwise.
- Communicate with the user in Chinese.
- When committing, use Conventional Commits and split commits by purpose.
- Treat runtime skill changes made during development as product development work, not documentation-only work. Use `feat`, `fix`, `chore`, or another appropriate type based on the runtime behavior being changed. Reserve `docs` for dev skill changes or documentation-only updates that do not change runtime agent behavior.
- Do not create or work on a `codex/`-prefixed branch.

## Current design assumptions

- The first supported article domain is AI news.
- Codex is invoked by a custom CLI in non-interactive mode.
- Each runtime invocation should have a narrow, repeatable prompt shape.
- The Web UI is local-first and does not imply a hosted service.
- Generated articles are intended to be readable first, not exhaustive archives of the source page.
- Metadata should support both Jekyll navigation and later statistics.

## Out of scope

This skill does not define:

- exact runtime article simplification rules;
- exact Jekyll/Chirpy Markdown syntax;
- scraping implementation details;
- database schema;
- UI framework choice.

Create or update more specific skills when those decisions become durable.
