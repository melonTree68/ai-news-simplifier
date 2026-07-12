const TEMPLATE: &str = include_str!("../prompt-template.md");

pub fn assemble(lang: &str, article_url: &str, sharer: &str, categories: &str, tags: &str) -> String {
    TEMPLATE
        .replace("{{lang}}", lang)
        .replace("{{article-url}}", article_url)
        .replace("{{sharer}}", sharer)
        .replace("{{categories}}", categories)
        .replace("{{tags}}", tags)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_every_placeholder() {
        let prompt = assemble(
            "cn",
            "https://example.com/article",
            "Alice",
            "\n- AI\n  - Models",
            "`inference`, `world-model`",
        );
        assert!(prompt.contains("Language: cn"));
        assert!(prompt.contains("News article: https://example.com/article"));
        assert!(prompt.contains("Sharer: Alice"));
        assert!(prompt.contains("subcategories: \n- AI\n  - Models"));
        assert!(prompt.contains("Existing tags: `inference`, `world-model`"));
        assert!(!prompt.contains("{{"));
    }
}
