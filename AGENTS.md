# Development and Runtime Guidelines

This project uses Codex both in development and during runtime. In development, you should only follow dev guidelines and use `dev`-prefixed skills; runtime guidelines and `runtime`-prefixed skills should be ignored. During runtime, you should only follow runtime guidelines and use `runtime`-prefixed skills; dev guidelines and `dev`-prefixed skills should be ignored.

## Dev guidelines

- Do not create or maintain the two standard project-local skills specified in global `AGENTS.md`. A `dev-workflow` skill should be maintained; note that this workflow is intended for development, not for runtime agents.
- All dev skills should have prefix `dev-`.
- If you are implementing a new feature, commit incrementally as you work: after each objective or meaningful unit of progress, not only after everything is done.
- Use English for code, skills, and CLI tools. Use Chinese only for communication.

## Runtime guidelines

Your task is to acquire provided AI news, convert it into a plain, readable article, and format it as a Jekyll post. For detailed instructions, use skills `runtime-article-acquisition`, `runtime-content-conversion`, and `runtime-jekyll-formatting` in that order. Necessary metadata will be provided in the prompt. Keep the narrative focused on simplifying AI news; do not add any subjective commentary or judgment of your own.
