use crate::model::Package;
use crate::parsers::toml_array;

/// Parses uv.lock. Only packages from a registry count: the project itself is `editable`/`virtual`.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    Ok(super::from_toml(toml_array(contents, "package")?, |p| {
        p.get("source").and_then(|s| s.get("registry")).is_some()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_registry_packages() {
        let input = r#"
version = 1

[[package]]
name = "my-app"
version = "0.1.0"
source = { editable = "." }

[[package]]
name = "requests"
version = "2.25.0"
source = { registry = "https://pypi.org/simple" }
"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "requests");
    }
}
