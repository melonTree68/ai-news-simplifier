use std::ffi::OsStr;
use std::path::Path;

pub fn quote(value: impl AsRef<OsStr>) -> String {
    let value = value.as_ref().to_string_lossy();
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

pub fn conversion_command(template: &str, repository: &Path, prompt: &Path) -> String {
    template
        .replace("/path/to/repo", &quote(repository))
        .replace("prompt.md", &quote(prompt))
}

pub fn serve_command(arguments: &[String]) -> String {
    let mut command = concat!(
        "source \"$(brew --prefix chruby)/share/chruby/chruby.sh\"",
        " && chruby ruby-3.4.1",
        " && bundle exec jekyll serve"
    )
    .to_owned();
    for argument in arguments {
        command.push(' ');
        command.push_str(&quote(argument));
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_spaces_and_single_quotes() {
        assert_eq!(quote("/tmp/a b's.md"), "'/tmp/a b'\"'\"'s.md'");
    }

    #[test]
    fn replaces_conversion_placeholders_with_quoted_paths() {
        let command = conversion_command(
            "tool -C /path/to/repo < prompt.md",
            Path::new("/tmp/repo with spaces"),
            Path::new("/tmp/a'b.md"),
        );
        assert_eq!(
            command,
            "tool -C '/tmp/repo with spaces' < '/tmp/a'\"'\"'b.md'"
        );
    }

    #[test]
    fn serve_arguments_are_individually_quoted() {
        let arguments = vec!["--livereload".into(), "--host=local machine".into()];
        assert_eq!(
            serve_command(&arguments),
            concat!(
                "source \"$(brew --prefix chruby)/share/chruby/chruby.sh\"",
                " && chruby ruby-3.4.1",
                " && bundle exec jekyll serve '--livereload' '--host=local machine'"
            )
        );
    }
}
