use crate::model::Package;
use crate::parsers::{strip_xml_comments, xml_attr, xml_tags};

/// Parses packages.config `<package id= version=>` entries.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let xml = strip_xml_comments(contents);
    Ok(xml_tags(&xml, "package")
        .into_iter()
        .filter_map(|tag| {
            Some(Package { name: xml_attr(tag, "id")?.into(), version: xml_attr(tag, "version")?.into(), ecosystem: "NuGet" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_packages() {
        let input = r#"<?xml version="1.0" encoding="utf-8"?>
<packages>
  <package id="Newtonsoft.Json" version="12.0.1" targetFramework="net48" />
  <!-- <package id="Old" version="1.0.0" /> -->
</packages>"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("Newtonsoft.Json", "12.0.1"));
    }
}
