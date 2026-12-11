use crate::model::Package;
use serde_json::Value;

/// Parses packages.lock.json (every target framework).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    let frameworks = json["dependencies"].as_object().ok_or("no \"dependencies\" key")?;
    Ok(frameworks
        .values()
        .filter_map(Value::as_object)
        .flatten()
        // "Project" entries are other projects in the solution, not NuGet packages.
        .filter(|(_, info)| info["type"] != "Project")
        .filter_map(|(name, info)| {
            Some(Package { name: name.clone(), version: info["resolved"].as_str()?.into(), ecosystem: "NuGet" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_frameworks() {
        let input = r#"{"version": 1, "dependencies": {"net8.0": {
            "Newtonsoft.Json": {"type": "Direct", "requested": "[12.0.1, )", "resolved": "12.0.1"},
            "MyLib": {"type": "Project"}}}}"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("Newtonsoft.Json", "12.0.1"));
    }
}
