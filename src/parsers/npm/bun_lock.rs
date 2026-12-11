use super::split_at_version;
use crate::model::Package;
use serde_json::Value;

/// Parses bun.lock (the text format; the old binary bun.lockb is not supported).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(&strip_trailing_commas(contents)).map_err(|e| e.to_string())?;
    let packages = json["packages"].as_object().ok_or("no \"packages\" key")?;
    Ok(packages
        .values()
        .filter_map(|entry| {
            // Entry is ["name@version", registry, {deps}, integrity]; the first item has the real name even for aliases.
            let (name, version) = split_at_version(entry[0].as_str()?)?;
            // workspace:, github:, file: entries are not registry packages.
            version.starts_with(|c: char| c.is_ascii_digit()).then(|| Package {
                name: name.into(),
                version: version.into(),
                ecosystem: "npm",
            })
        })
        .collect())
}

/// bun.lock is JSON with trailing commas, which serde_json rejects.
fn strip_trailing_commas(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut in_str, mut escaped) = (false, false);
    for (i, c) in s.char_indices() {
        if in_str {
            match c {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                '"' => in_str = false,
                _ => {}
            }
        } else if c == '"' {
            in_str = true;
        } else if c == ',' && matches!(s[i + 1..].trim_start().chars().next(), Some('}' | ']')) {
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bun_lock() {
        let input = r#"{
  "lockfileVersion": 1,
  "workspaces": { "": { "name": "app", }, },
  "packages": {
    "@babel/core": ["@babel/core@7.24.0", "", {}, "sha512-a,]"],
    "my-alias": ["minimist@1.2.0", "", {}, "sha512-b"],
    "ws": ["ws@workspace:packages/ws"],
  },
}"#;
        let mut got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        got.sort();
        assert_eq!(got, ["@babel/core@7.24.0", "minimist@1.2.0"]);
    }
}
