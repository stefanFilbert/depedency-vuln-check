pub mod npm;

/// Key of a `key:` YAML line at exactly `indent` spaces, quotes removed.
pub fn yaml_key(line: &str, indent: usize) -> Option<&str> {
    let rest = line.strip_prefix(&" ".repeat(indent)).filter(|r| !r.starts_with(' '))?;
    Some(rest.trim_end().strip_suffix(':')?.trim_matches(|c| c == '\'' || c == '"'))
}
