---
name: runtime-article-acquisition
description: Acquire a supplied news article during runtime, reconstruct its useful source content faithfully as an intermediate Markdown post, and localize relevant images, audio, and video. Use as the first runtime stage before runtime-content-conversion.
---

# Runtime Article Acquisition

## Scope

Acquire and preserve the source. Do not simplify claims, rewrite prose, choose semantic metadata, or apply final Chirpy formatting.

Produce a file-based handoff so later stages do not need to reacquire the source:

- `_posts/YYYY-MM-DD-source-<post-name>.md`;
- `assets/posts/<post-name>/{images,audio,video}`.

## Acquire the article

Unless the prompt already contains the complete source, acquire the article with this command, replacing `<source-url>` with the supplied URL:

```bash
curl -sS -A 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 Chrome/126.0 Safari/537.36' -o /tmp/article-source.html '<source-url>'
```

Parse `/tmp/article-source.html` with Python in conda environment `daily`, which provides `beautifulsoup4`, `lxml`, and `html5lib`. Use Beautiful Soup with `lxml` first and reparse the same bytes with `html5lib` only when the expected article container is missing or malformed:

```python
from pathlib import Path
from bs4 import BeautifulSoup

raw = Path("/tmp/article-source.html").read_bytes()
soup = BeautifulSoup(raw, "lxml")
# After identifying the site-specific article selector:
if soup.select_one(article_selector) is None:
    soup = BeautifulSoup(raw, "html5lib")
article = soup.select_one(article_selector)
```

Traverse `article` in document order and collect text and media in the same pass. Do not flatten the body with `get_text()` before recording media positions. Do not substitute a page summary, search result, or alternate source for the supplied article.

Capture the title, publication time, author or publisher, canonical URL, structure, and links. Exclude navigation, comments, recommendations, tracking elements, and other page chrome.

For WeChat public articles:

- parse `#js_content`;
- read lazy images from `data-src` as well as `src`;
- inspect `iframe.video_iframe`, `data-mpvid`, `data-cover`, and `data-ratio`;
- inspect `video_page_infos` and `mp_video_trans_info` for MP4 renditions;
- inspect audio/custom media elements instead of limiting extraction to `<img>`;
- use `ori_create_time` when JavaScript generates the visible timestamp.

Saving HTML does not download embedded media; treat it as an index of external resources.

If acquisition fails, stop without leaving an intermediate post or partial media directory.

## Name the handoff

Build `<post-name>` as an English ASCII kebab-case slug from the source title. Use the acquisition date in `Asia/Shanghai` for the intermediate filename. If either the intermediate path or media directory exists, append `-2`, `-3`, and so on to `<post-name>` until both are free.

## Localize media

Do not download obvious junk such as logos, decorative separators, follow/share prompts, advertisements, contact or recruitment images, community QR codes, tracking pixels, or meaningless duplicates. When relevance is uncertain, retain the resource for conversion to decide.

Download retained resources into the matching `images`, `audio`, or `video` directory. Use semantic ASCII names when clear, otherwise stable ordered names. Preserve aspect ratios and download video posters when available.

Download videos immediately after extracting their signed URLs because the signatures may expire quickly. Treat HTTP 401/403 responses, empty or zero-byte files, and media validation failures as signs that a signed URL may have expired. In that case, reacquire the article, extract a fresh signed URL, and download it immediately.

Validate that each response is the expected media type rather than HTML or an error page. For audio and video, verify container, codec, duration, and full decoding. Reference only local paths in the intermediate; do not expose temporary CDN authorization URLs.

For browser video, choose once before download: among publisher-provided renditions no wider than 1280 pixels, select the highest-resolution MP4. If none qualify, select the smallest rendition above 1280 pixels. Prefer H.264 `yuv420p` with AAC or no audio. If the selected file does not meet that codec profile, transcode it to H.264/AAC with normalized timestamps and fast-start metadata before referencing it.

## Write the intermediate

Faithfully reproduce useful source text and retained media in their original order. Only remove the junk listed above and apply necessary Markdown or minimal HTML formatting.

Use minimal front matter:

```yaml
---
title: "Original source title"
date: 2026-07-08 11:45:18 +0800
source_url: "https://example.com/article"
source_author: "Publisher or author"
acquisition_intermediate: true
render_with_liquid: false
---
```

Omit `source_author` if unavailable. Do not add converted metadata, commentary, fact-checking, or a synthesized links section.

Before handoff, verify that every local media reference exists. Leave the intermediate in place; `runtime-jekyll-formatting` deletes it after the final post succeeds.
