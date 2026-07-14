const TEMPLATE: &str = include_str!("../prompt-template.md");

pub fn assemble(lang: &str, article_url: &str, sharer: &str, categories: &str, tags: &str) -> String {
    assemble_template(TEMPLATE, lang, article_url, sharer, categories, tags)
}

pub fn editable(lang: &str, article_url: &str, sharer: &str, categories: &str, tags: &str) -> String {
    let mut output = TEMPLATE.trim_end().to_owned();
    output.push_str("\n\n# Placeholder values (comment lines are ignored):\n");
    append_value_comment(&mut output, "{{lang}}", lang);
    append_value_comment(&mut output, "{{article-url}}", article_url);
    append_value_comment(&mut output, "{{sharer}}", sharer);
    append_value_comment(&mut output, "{{categories}}", categories);
    append_value_comment(&mut output, "{{tags}}", tags);
    output
}

pub fn assemble_edited(
    edited: &str,
    lang: &str,
    article_url: &str,
    sharer: &str,
    categories: &str,
    tags: &str,
) -> String {
    let mut template = edited
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    if edited.ends_with('\n') {
        template.push('\n');
    }
    assemble_template(&template, lang, article_url, sharer, categories, tags)
}

fn assemble_template(
    template: &str,
    lang: &str,
    article_url: &str,
    sharer: &str,
    categories: &str,
    tags: &str,
) -> String {
    template
        .replace("{{lang}}", lang)
        .replace("{{article-url}}", article_url)
        .replace("{{sharer}}", sharer)
        .replace("{{categories}}", categories)
        .replace("{{tags}}", tags)
}

fn append_value_comment(output: &mut String, placeholder: &str, value: &str) {
    output.push_str("# ");
    output.push_str(placeholder);
    output.push_str(":\n");
    for line in value.lines() {
        output.push_str("#   ");
        output.push_str(line);
        output.push('\n');
    }
    if value.is_empty() {
        output.push_str("#\n");
    }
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

    #[test]
    fn editable_prompt_keeps_placeholders_and_comments_actual_values() {
        let prompt = editable(
            "cn",
            "https://example.com/article",
            "Alice",
            "\n- AI\n  - Models",
            "`inference`",
        );
        assert!(prompt.contains("Language: {{lang}}"));
        assert!(prompt.contains("# {{categories}}:\n#   \n#   - AI\n#     - Models"));
        assert!(prompt.contains("#   https://example.com/article"));
    }

    #[test]
    fn edited_prompt_discards_comments_before_replacing_placeholders() {
        let edited = "Custom {{lang}}\n  # ignored {{sharer}}\nKeep this # text\n";
        let prompt = assemble_edited(edited, "en", "url", "Alice", "None", "None");
        assert_eq!(prompt, "Custom en\nKeep this # text\n");
        assert!(!prompt.contains("Alice"));
    }
}
