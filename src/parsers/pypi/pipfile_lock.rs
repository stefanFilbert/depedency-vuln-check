use crate::model::Package;
use serde_json::Value;

/// Parses Pipfile.lock ("default" and "develop" sections).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    Ok(["default", "develop"]
        .iter()
        .filter_map(|section| json[section].as_object())
        .flatten()
        .filter_map(|(name, info)| {
            // Git and path dependencies have no "version".
            let version = info["version"].as_str()?.strip_prefix("==")?;
            Some(Package { name: name.clone(), version: version.into(), ecosystem: "PyPI" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_both_sections() {
        let input = r#"{"_meta": {}, "default": {"django": {"version": "==3.2.0"}, "mylib": {"git": "https://x"}},
                         "develop": {"pytest": {"version": "==7.0.0"}}}"#;
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["django@3.2.0", "pytest@7.0.0"]);
    }
}
