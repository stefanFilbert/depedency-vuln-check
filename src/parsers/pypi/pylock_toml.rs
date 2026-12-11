use crate::model::Package;
use crate::parsers::toml_array;

/// Parses pylock.toml (PEP 751).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    // vcs/directory/archive packages are not index releases.
    Ok(super::from_toml(toml_array(contents, "packages")?, |p| {
        ["vcs", "directory", "archive"].iter().all(|k| p.get(k).is_none())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pylock() {
        let input = r#"
lock-version = "1.0"

[[packages]]
name = "requests"
version = "2.25.0"
index = "https://pypi.org/simple"

[[packages]]
name = "mylib"
vcs = { type = "git", url = "https://x", commit-id = "abc" }
"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "requests");
    }
}
