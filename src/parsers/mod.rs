pub mod npm;
pub mod pypi;
pub mod maven;
pub mod go;
pub mod crates_io;
pub mod packagist;
pub mod rubygems;
pub mod nuget;
pub mod pub_dev;
pub mod hex;
pub mod conan;
pub mod hackage;
pub mod cran;

/// Every table in the top-level TOML array `key` (e.g. each `[[package]]`).
pub fn toml_array(contents: &str, key: &str) -> Result<Vec<toml::Value>, String> {
    let mut doc: toml::Table = contents.parse().map_err(|e: toml::de::Error| e.to_string())?;
    Ok(match doc.remove(key) {
        Some(toml::Value::Array(a)) => a,
        _ => Vec::new(),
    })
}

/// Key of a `key:` YAML line at exactly `indent` spaces, quotes removed.
pub fn yaml_key(line: &str, indent: usize) -> Option<&str> {
    let rest = line.strip_prefix(&" ".repeat(indent)).filter(|r| !r.starts_with(' '))?;
    Some(rest.trim_end().strip_suffix(':')?.trim_matches(|c| c == '\'' || c == '"'))
}

/// `xml` with `<!-- -->` comments removed, so commented-out dependencies are not reported.
pub fn strip_xml_comments(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len());
    let mut rest = xml;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        rest = rest[start..].find("-->").map_or("", |end| &rest[start + end + 3..]);
    }
    out + rest
}

/// The attribute text of each `<name ...>` opening tag.
pub fn xml_tags<'a>(xml: &'a str, name: &str) -> Vec<&'a str> {
    let open = format!("<{name}");
    xml.match_indices(&open)
        .filter_map(|(i, _)| {
            let rest = &xml[i + open.len()..];
            // `<package` must not match `<packages>`.
            rest.starts_with(|c: char| c.is_whitespace() || c == '/' || c == '>')
                .then(|| &rest[..rest.find('>').unwrap_or(rest.len())])
        })
        .collect()
}

/// Value of attribute `name` in a tag's attribute text.
// shortcut: double-quoted attributes only; single quotes are legal XML but no tool we read writes them.
pub fn xml_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let pat = format!("{name}=\"");
    let (i, _) = tag.match_indices(&pat).find(|(i, _)| tag[..*i].ends_with(char::is_whitespace))?;
    let value = &tag[i + pat.len()..];
    Some(&value[..value.find('"')?])
}

/// Trimmed text of the first `<name>...</name>` element.
pub fn xml_text<'a>(xml: &'a str, name: &str) -> Option<&'a str> {
    let start = xml.find(&format!("<{name}>"))? + name.len() + 2;
    let end = start + xml[start..].find(&format!("</{name}>"))?;
    Some(xml[start..end].trim())
}
