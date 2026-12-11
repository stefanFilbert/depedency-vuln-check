use crate::model::Package;
use crate::parsers::toml_array;

/// Parses pdm.lock.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    // VCS, local path and direct URL packages are not PyPI releases.
    Ok(super::from_toml(toml_array(contents, "package")?, |p| {
        ["git", "hg", "svn", "bzr", "path", "url"].iter().all(|k| p.get(k).is_none())
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pdm_lock() {
        let input = r#"
[metadata]
lock_version = "4.4"

[[package]]
name = "requests"
version = "2.25.0"

[[package]]
name = "mylib"
version = "0.1.0"
git = "https://x"
"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "requests");
    }
}
