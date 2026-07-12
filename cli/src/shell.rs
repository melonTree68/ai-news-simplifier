use std::ffi::OsStr;

pub fn quote(value: impl AsRef<OsStr>) -> String {
    let value = value.as_ref().to_string_lossy();
    format!("'{}'", value.replace('\'', "'\"'\"'"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_spaces_and_single_quotes() {
        assert_eq!(quote("/tmp/a b's.md"), "'/tmp/a b'\"'\"'s.md'");
    }
}
