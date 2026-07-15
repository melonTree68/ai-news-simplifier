---
name: runtime-content-conversion
description: Convert and rewrite an acquired AI news intermediate post and accompanying metadata into plain, readable content focused on technical substance. Use as the second runtime stage after runtime-article-acquisition and before runtime-jekyll-formatting.
---

# Conversion Instructions

## Scope and input

Read the faithful intermediate Markdown file and localized media produced by `runtime-article-acquisition`. Do not fetch the source article, redownload media, reconstruct omitted source structure, or modify the acquisition intermediate file.

Use the language specified in the prompt for the article. `en` stands for English and `cn` for (Simplified) Chinese.

## Main body

### Output wording

- Never use `不是...而是...` constructions or equivalent contrastive reframing in your own writing.
- Keep non-Chinese personal names and related terms in non-Chinese forms, such as Schrödinger, Pauli, Monte Carlo, and Gauss; never translate them into Chinese.
- Never use `文章称`, `团队称`, `发布方称`, `根据发布材料`, and similar attribution phrases.
- Use ASCII parentheses `(...)`, including in Chinese articles; never use full-width Chinese parentheses `（...）`.
- Never use corner brackets `「...」`; use context-appropriate ASCII quotation marks instead.
- Insert spaces between Chinese and English text.
- Follow the math delimiter requirements in `runtime-jekyll-formatting` skill and `runtime-jekyll-formatting/references/2019-08-08-text-and-typography.md` exactly.
- Typeset all mathematical content as math; never use bare Unicode symbols such as `ε` or inline code such as `` `O(d · polylog(1/ε))` ``.

### Contents conversion

Core idea: The converted news article should be plain and readable. Focus on technical contents.

- Avoid exclamatory phrasing and excessive exclamation marks.
- Avoid absolute claims such as "全球首个""地表最强""彻底""全部".
- Avoid repeatedly using superlatives without sufficient qualification.
- Avoid war, violence, conquest, or winner-versus-loser metaphors.
- Avoid framing routine product releases as historic turning points.
- Avoid manufacturing urgency with wording such as "刚刚""终于""一口气".
- Avoid fear- or awe-inducing descriptions such as "恐怖""后背发凉""疯狂".
- Avoid exaggerated anthropomorphism and dramatic storytelling.
- Avoid colloquial hype terms such as "杀疯了""屠榜""王牌""神器".
- Avoid presenting benchmark differences as crushing or total victories.
- Avoid sweeping conclusions based on a single ranking or selected metric.
- Avoid promotional claims disguised as neutral reporting.
- Avoid clickbait questions, cliffhangers, and deliberately fragmented sentences.
- Avoid overusing "真正""首次""历史性" to inflate significance.
- Avoid nationalist or identity-based triumphalism when it is irrelevant to the technical facts.

Typical counterexamples:

- AI 圈大地震/大海啸
- 奥特曼 (Sam Altman) 瘫坐在地
- 全体程序员被判死刑
- 杀疯了 / 杀出重围 / 一口气打穿
- 干翻对手 / 碾压整条产品线
- 屠榜 / 霸榜
- 掀翻 Grok / 抢走王座 / 新王登场
- 全球首个 / 国内首个 / 地表最强
- 超级应用 / 亮王牌 / 杀手锏
- 开胃菜 / 正菜上桌
- 产能炸了 / 快撑爆了
- 天堑鸿沟 / 最难的拼图 / 硬骨头
- 覆盖面堪称恐怖 / 资本疯狂
- 最扎心的悖论 / 让人后背发凉
- 全军覆没 / 考了个底朝天
- 竞赛的终点线正在消失
- 国产算力半壁江山 / 历史性窗口已经打开

Feel free to

- delete parts that are irrelevant to the technical contents (e.g., promotion-purposed sentences and paragraphs, and decoration-purposed images);
- remove images and videos that add little value to the technical content;
- reorder the article's narrative structure to make the core useful technical thread prominent and clear without omitting any valid technical content;
- reformat the article for Markdown.

### External resources

Use only resources localized by acquisition; do not download media. Explicitly evaluate whether each resource is necessary to illustrate technical content, and delete it if not. A standalone celebrity portrait is unnecessary; project demo resources must be retained. Do not rename the temporary `<post-name>` media directory.

### Links section

Add a `Links` or `相关链接` section at the end of the article.

Template (English):

```markdown
### Links

- [Original article](https://example.com/article): https://example.com/article
- Relevant paper: Name of the relevant paper
  - Venue: VENUE, year
  - [arXiv](https://arxiv.org/abs/arxivid): https://arxiv.org/abs/arxivid
  - [Website](https://example.com/project/website): https://example.com/project/website
- Relevant paper: Name of another relevant paper
  - Venue: VENUE, year
  - [arXiv](https://arxiv.org/abs/arxivid): https://arxiv.org/abs/arxivid
  - [Website](https://example.com/project/website): https://example.com/project/website
```

Template (Chinese):

```markdown
### 相关链接

- [原文章](https://example.com/article)：https://example.com/article
- 相关论文：Name of the relevant paper
  - 发表场所：VENUE, year
  - [arXiv](https://arxiv.org/abs/arxivid)：https://arxiv.org/abs/arxivid
  - [主页](https://example.com/project/website)：https://example.com/project/website
- 相关论文：Name of another relevant paper
  - 发表场所：VENUE, year
  - [arXiv](https://arxiv.org/abs/arxivid)：https://arxiv.org/abs/arxivid
  - [主页](https://example.com/project/website)：https://example.com/project/website
```

- Sort papers by relevance to the news article.
- Actively search for papers and project links such as arXiv only for research directly mentioned in the article, even when the source omits the links. Do not add papers that merely cover a related topic.
- Use English for `VENUE, year` even if the article's main language is Chinese.
- If the paper has not yet been published or its venue cannot be identified, do not include the venue bullet item.
- If the arXiv page cannot be found, write `- arXiv: not found` or `- arXiv：未找到`.
- If the project website cannot be found from the paper PDF (primarily check the abstract), do not include the website bullet item.

## Front matter

Include at least the following front matter fields.

- `title`: should be descriptive, plain, and readable.
- `date`: Use the publication date of the input news article in UTC+8.
- `description`: Summarize or describe the news in no more than several sentences.
- `categories`:
  - Use title case.
  - Do not use broad labels such as `AI`,`Research`, or `Machine Learning`; every article is already AI news (or sometimes quantum science news), so such categories do not distinguish topics.
  - Use a subcategory only when it adds useful distinction; a category alone is valid, and unnecessary subdivision makes the taxonomy too narrow.
  - Treat a subcategory as a child of its category, never as a peer or independent second category.
  - Propose the category (and subcategory, if applicable) first independently of existing ones. Existing categories and subcategories are provided in the prompt. If your proposed category (and/or subcategory) is semantically identical to an existing one, use the existing one for consistency and simplicity.
  - Examples: `[Quantum Science]`, `[AI Safety]` `[Embodied AI, World Models]`, `[LLM, Reinforcement Learning]`, `[LLM, Reward Modeling]`
- `tags`:
  - Use lowercase ASCII-friendly slugs.
  - If using a company-name tag, use one only for a major company likely to recur, such as `nvidia`, `openai`, `anthropic`, `deepseek`, `bytedance`, or `moonshot-ai`; omit company-name tags for small companies unlikely to recur.
  - Use a conference or journal name as a tag only when the news itself is about that venue; do not add a venue tag merely because a paper covered by the news was published there.
  - Do not add tags outside technical domains, such as `child-safety`.
  - Do not use broad tags such as `ai-alignment`.
  - Do not use multiple tags with the same meaning in one article; for example, choose either `npu` or `ascend`, not both, when they identify the same Huawei accelerator topic.
  - Propose the tags first independently of existing ones. Existing tags are provided in the prompt. If your proposed tags are semantically identical to existing ones, use the existing ones for consistency and simplicity.
- `source_url`: URL of the original news article; provided in the prompt
- `sharer`: the person who shared the news with me; use `unknown` if not explicitly provided in the prompt
