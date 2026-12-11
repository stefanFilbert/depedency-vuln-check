use crate::model::Package;
use crate::parsers::{strip_xml_comments, xml_attr, xml_tags};

/// Parses gradle/verification-metadata.xml `<component group= name= version=>` entries.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let xml = strip_xml_comments(contents);
    Ok(xml_tags(&xml, "component")
        .into_iter()
        .filter_map(|tag| {
            Some(Package {
                name: format!("{}:{}", xml_attr(tag, "group")?, xml_attr(tag, "name")?),
                version: xml_attr(tag, "version")?.into(),
                ecosystem: "Maven",
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_components() {
        let input = r#"<verification-metadata><components>
  <component group="org.apache.logging.log4j" name="log4j-core" version="2.14.1">
    <artifact name="log4j-core-2.14.1.jar"><sha256 value="x"/></artifact>
  </component>
  <!-- <component group="a" name="b" version="1"> -->
</components></verification-metadata>"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("org.apache.logging.log4j:log4j-core", "2.14.1"));
    }
}
