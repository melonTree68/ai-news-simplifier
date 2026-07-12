use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Default, PartialEq)]
pub struct Taxonomy {
    categories: BTreeMap<String, BTreeSet<String>>,
    tags: BTreeSet<String>,
}

#[derive(Debug, Deserialize)]
struct FrontMatter {
    #[serde(default)]
    categories: Option<Vec<String>>,
    #[serde(default)]
    tags: Option<Vec<String>>,
}

pub fn collect(posts_dir: &Path) -> Result<(Taxonomy, Vec<String>)> {
    let mut paths = fs::read_dir(posts_dir)
        .with_context(|| format!("failed to read {}", posts_dir.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| matches!(path.extension().and_then(|value| value.to_str()), Some("md" | "markdown")))
        .collect::<Vec<_>>();
    paths.sort();

    let mut taxonomy = Taxonomy::default();
    let mut warnings = Vec::new();
    for path in paths {
        match parse_post(&path) {
            Ok(front_matter) => taxonomy.insert(front_matter),
            Err(error) => warnings.push(format!("{}: {error:#}", path.display())),
        }
    }
    Ok((taxonomy, warnings))
}

impl Taxonomy {
    fn insert(&mut self, front_matter: FrontMatter) {
        if let Some(categories) = front_matter.categories {
            if let Some(category) = categories.first() {
                let subcategories = self.categories.entry(category.clone()).or_default();
                if let Some(subcategory) = categories.get(1) {
                    subcategories.insert(subcategory.clone());
                }
            }
        }
        if let Some(tags) = front_matter.tags {
            self.tags.extend(tags);
        }
    }

    pub fn categories_prompt(&self) -> String {
        if self.categories.is_empty() {
            return "None".into();
        }
        let mut output = String::new();
        for (category, subcategories) in &self.categories {
            output.push_str("\n- ");
            output.push_str(category);
            for subcategory in subcategories {
                output.push_str("\n  - ");
                output.push_str(subcategory);
            }
        }
        output
    }

    pub fn tags_prompt(&self) -> String {
        if self.tags.is_empty() {
            return "None".into();
        }
        self.tags
            .iter()
            .map(|tag| format!("`{tag}`"))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn parse_post(path: &PathBuf) -> Result<FrontMatter> {
    let contents = fs::read_to_string(path).context("failed to read post")?;
    let yaml = extract_front_matter(&contents).context("missing YAML front matter")?;
    let front_matter: FrontMatter = serde_yaml::from_str(yaml).context("invalid YAML front matter")?;
    if front_matter.categories.as_ref().is_some_and(|values| values.len() > 2) {
        anyhow::bail!("categories must contain at most two strings");
    }
    Ok(front_matter)
}

fn extract_front_matter(contents: &str) -> Option<&str> {
    let contents = contents.strip_prefix("---\n").or_else(|| contents.strip_prefix("---\r\n"))?;
    let end = contents.find("\n---\n").or_else(|| contents.find("\r\n---\r\n"))?;
    Some(&contents[..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_post(dir: &Path, name: &str, front_matter: &str) {
        fs::write(dir.join(name), format!("---\n{front_matter}\n---\nBody\n")).unwrap();
    }

    #[test]
    fn collects_inline_and_multiline_taxonomy_in_sorted_order() {
        let temp = tempfile::tempdir().unwrap();
        write_post(temp.path(), "b.md", "categories: [AI, Models]\ntags:\n  - world-model\n  - ai");
        write_post(temp.path(), "a.markdown", "categories:\n  - AI\n  - Agents\ntags: [ai, agents]");
        let (taxonomy, warnings) = collect(temp.path()).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(taxonomy.categories_prompt(), "\n- AI\n  - Agents\n  - Models");
        assert_eq!(taxonomy.tags_prompt(), "`agents`, `ai`, `world-model`");
    }

    #[test]
    fn supports_one_category_and_empty_tags() {
        let temp = tempfile::tempdir().unwrap();
        write_post(temp.path(), "post.md", "categories: [Research]\ntags: []");
        let (taxonomy, _) = collect(temp.path()).unwrap();
        assert_eq!(taxonomy.categories_prompt(), "\n- Research");
        assert_eq!(taxonomy.tags_prompt(), "None");
    }

    #[test]
    fn warns_and_skips_malformed_posts() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("bad.md"), "No front matter").unwrap();
        write_post(temp.path(), "good.md", "categories: [AI, News]\ntags: [valid]");
        let (taxonomy, warnings) = collect(temp.path()).unwrap();
        assert_eq!(warnings.len(), 1);
        assert_eq!(taxonomy.tags_prompt(), "`valid`");
    }
}
