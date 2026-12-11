use crate::model::Package;
use crate::parsers::toml_array;

/// Parses Cargo.lock. Workspace crates (no source) and git crates are skipped: they are not crates.io releases.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    Ok(toml_array(contents, "package")?
        .iter()
        .filter(|p| p.get("source").and_then(|s| s.as_str()).is_some_and(|s| s.starts_with("registry+") || s.starts_with("sparse+")))
        .filter_map(|p| {
            Some(Package {
                name: p.get("name")?.as_str()?.into(),
                version: p.get("version")?.as_str()?.into(),
                ecosystem: "crates.io",
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_registry_crates() {
        let input = r#"
version = 4

[[package]]
name = "my-app"
version = "0.1.0"

[[package]]
name = "time"
version = "0.1.43"
source = "registry+https://github.com/rust-lang/crates.io-index"

[[package]]
name = "forked"
version = "1.0.0"
source = "git+https://github.com/a/forked#abc"
"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("time", "0.1.43"));
    }
}
