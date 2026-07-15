---
name: dev-site-customization
description: Maintain and extend project-local customizations of the Jekyll Chirpy site, especially overridden layouts, locale strings, and presentation behavior. Use during development when inspecting, changing, testing, or upgrading files that intentionally diverge from the upstream Chirpy theme.
---

# Site Customizations

Keep each intentional divergence from upstream Chirpy in its own `Customization:` section. When changing one, update its behavior, implementation, and upgrade notes in the same section. Inspect the corresponding source under `/Users/zhijiechen/Documents/jekyll-theme-chirpy` before copying or refreshing an override.

## Customization: Post sharer attribution

### Behavior

- Replace Chirpy's `By <author>` attribution with `Shared by <sharer>`.
- Read `sharer` from the post front matter.
- Hide the entire attribution when `sharer` is absent or exactly `unknown`.
- Read the `Shared by` label from `site.data.locales[lang].post.shared_by` rather than hard-coding it in the layout.

### Implementation

- `_layouts/post.html` is a project-local override copied from Chirpy 7.6.0. Its post metadata block conditionally renders `page.sharer` and no longer reads `page.author`, `page.authors`, `_data/authors.yml`, or the `site.social` author fallback.
- `_data/locales/en.yml` defines `post.shared_by: Shared by`.
- Runtime-generated posts already carry the required `sharer` front matter through `runtime-jekyll-formatting`.

### Upgrade notes

When upgrading Chirpy, compare the upstream `_layouts/post.html` with the local override and reapply this conditional attribution without discarding unrelated upstream layout changes. Preserve the locale lookup and hidden states described above.
