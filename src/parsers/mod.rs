pub mod npm;
pub mod pypi;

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
