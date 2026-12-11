use crate::model::Package;
use serde_json::Value;

/// Parses a .NET `<app>.deps.json` ("libraries" keyed by "Name/Version").
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    let libraries = json["libraries"].as_object().ok_or("no \"libraries\" key")?;
    Ok(libraries
        .iter()
        .filter(|(_, info)| info["type"] == "package") // "project" = the app itself
        .filter_map(|(key, _)| {
            let (name, version) = key.split_once('/')?;
            Some(Package { name: name.into(), version: version.into(), ecosystem: "NuGet" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_libraries() {
        let input = r#"{"libraries": {"MyApp/1.0.0": {"type": "project"}, "Newtonsoft.Json/12.0.1": {"type": "package"}}}"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("Newtonsoft.Json", "12.0.1"));
    }
}
