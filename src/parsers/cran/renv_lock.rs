use crate::model::Package;
use serde_json::Value;

/// Parses renv.lock. Only `"Source": "Repository"` packages (CRAN and mirrors) count; GitHub/Bioconductor ones are skipped.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    let packages = json["Packages"].as_object().ok_or("no \"Packages\" key")?;
    Ok(packages
        .values()
        .filter(|p| p["Source"] == "Repository")
        .filter_map(|p| {
            Some(Package { name: p["Package"].as_str()?.into(), version: p["Version"].as_str()?.into(), ecosystem: "CRAN" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_repository_packages() {
        let input = r#"{"R": {"Version": "4.3.0"}, "Packages": {
            "jsonlite": {"Package": "jsonlite", "Version": "1.8.0", "Source": "Repository", "Repository": "CRAN"},
            "mypkg": {"Package": "mypkg", "Version": "0.1.0", "Source": "GitHub"}}}"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("jsonlite", "1.8.0"));
    }
}
