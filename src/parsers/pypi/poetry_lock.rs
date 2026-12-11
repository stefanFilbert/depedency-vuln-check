use crate::model::Package;
use crate::parsers::toml_array;

/// Parses poetry.lock.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    Ok(super::from_toml(toml_array(contents, "package")?, |p| {
        // git/directory/file/url sources are not PyPI releases; "legacy" is a private index mirror and stays.
        let source = p.get("source").and_then(|s| s.get("type")).and_then(|t| t.as_str());
        !matches!(source, Some("git" | "directory" | "file" | "url"))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_non_pypi_sources() {
        let input = r#"
[[package]]
name = "django"
version = "3.2.0"

[[package]]
name = "mylib"
version = "0.1.0"
[package.source]
type = "git"
url = "https://x"
"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("django", "3.2.0"));
    }
}
