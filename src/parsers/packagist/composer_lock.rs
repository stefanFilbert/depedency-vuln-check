use crate::model::Package;
use serde_json::Value;

/// Parses composer.lock ("packages" and "packages-dev").
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    Ok(["packages", "packages-dev"]
        .iter()
        .filter_map(|key| json[key].as_array())
        .flatten()
        .filter_map(|p| {
            Some(Package { name: p["name"].as_str()?.into(), version: p["version"].as_str()?.into(), ecosystem: "Packagist" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_sections() {
        let input = r#"{"packages": [{"name": "guzzlehttp/guzzle", "version": "7.4.0"}],
                         "packages-dev": [{"name": "phpunit/phpunit", "version": "9.5.0"}]}"#;
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["guzzlehttp/guzzle@7.4.0", "phpunit/phpunit@9.5.0"]);
    }
}
