use crate::model::Package;
use crate::parsers::{strip_xml_comments, xml_text};

/// Parses the `<dependency>` entries of a pom.xml that carry a version.
// shortcut: no parent POM, BOM import or transitive resolution; versions managed elsewhere are skipped. Use a gradle/maven lockfile or `mvn dependency:tree` output for full coverage.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let xml = strip_xml_comments(contents);
    let properties = xml_text(&xml, "properties").unwrap_or("");
    // The project's own <version> sits before <dependencies>/<build>; <parent> has its own <version>, used as fallback.
    let head_end = ["<dependencyManagement>", "<dependencies>", "<build>"].iter().filter_map(|t| xml.find(t)).min();
    let head = &xml[..head_end.unwrap_or(xml.len())];
    let parent = xml_text(head, "parent");
    let own = match head.split_once("<parent>") {
        Some((before, rest)) => format!("{before}{}", rest.split_once("</parent>").map_or("", |(_, after)| after)),
        None => head.to_string(),
    };
    let project_version = xml_text(&own, "version").or_else(|| xml_text(parent?, "version")).map(String::from);
    let resolve = |v: &str| -> Option<String> {
        match v.strip_prefix("${").and_then(|k| k.strip_suffix('}')) {
            None => Some(v.into()),
            Some("project.version" | "pom.version") => project_version.clone(),
            Some(key) => xml_text(properties, key).filter(|p| !p.contains("${")).map(String::from),
        }
    };
    Ok(xml
        .split("<dependency>")
        .skip(1)
        .filter_map(|block| {
            let block = block.split("</dependency>").next()?;
            let name = format!("{}:{}", resolve(xml_text(block, "groupId")?)?, resolve(xml_text(block, "artifactId")?)?);
            let version = resolve(xml_text(block, "version")?)?;
            // Ranges like [1.0,2.0) are not a single version.
            (!version.starts_with(['[', '('])).then_some(Package { name, version, ecosystem: "Maven" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_properties() {
        let input = r#"<project>
  <parent><groupId>p</groupId><artifactId>p</artifactId><version>9.9</version></parent>
  <artifactId>app</artifactId>
  <version>1.0.0</version>
  <properties><log4j.version>2.14.1</log4j.version></properties>
  <dependencies>
    <dependency><groupId>org.apache.logging.log4j</groupId><artifactId>log4j-core</artifactId><version>${log4j.version}</version></dependency>
    <dependency><groupId>com.acme</groupId><artifactId>sibling</artifactId><version>${project.version}</version></dependency>
    <dependency><groupId>junit</groupId><artifactId>junit</artifactId></dependency>
    <dependency><groupId>x</groupId><artifactId>y</artifactId><version>${missing}</version></dependency>
    <!-- <dependency><groupId>a</groupId><artifactId>b</artifactId><version>1</version></dependency> -->
  </dependencies>
</project>"#;
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["org.apache.logging.log4j:log4j-core@2.14.1", "com.acme:sibling@1.0.0"]);
    }
}
