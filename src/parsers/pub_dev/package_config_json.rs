use crate::model::Package;
use serde_json::Value;

/// Parses .dart_tool/package_config.json; versions come from pub-cache paths like `.../hosted/pub.dev/http-0.13.0`.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    let packages = json["packages"].as_array().ok_or("no \"packages\" key")?;
    Ok(packages
        .iter()
        .filter_map(|p| {
            let name = p["name"].as_str()?;
            let uri = p["rootUri"].as_str()?;
            // Path, git and SDK packages are not under hosted/.
            if !uri.contains("/hosted/") {
                return None;
            }
            let dir = uri.trim_end_matches('/').rsplit('/').next()?;
            let version = dir.strip_prefix(name)?.strip_prefix('-')?;
            Some(Package { name: name.into(), version: version.into(), ecosystem: "Pub" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_versions_from_paths() {
        let input = r#"{"configVersion": 2, "packages": [
            {"name": "http", "rootUri": "file:///home/u/.pub-cache/hosted/pub.dev/http-0.13.0", "packageUri": "lib/"},
            {"name": "my_app", "rootUri": "../", "packageUri": "lib/"}]}"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("http", "0.13.0"));
    }
}
