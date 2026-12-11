use crate::model::Package;

/// Parses mix.lock entries like `"plug": {:hex, :plug, "1.14.0", ...}`; :git and :path entries are skipped.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    Ok(contents
        .lines()
        .filter_map(|line| {
            // The atom after :hex is the real Hex package name (the map key can be an alias).
            let mut parts = line.split_once("{:hex, :")?.1.split(", ");
            let name = parts.next()?.trim_matches('"');
            let version = parts.next()?.trim_matches('"');
            Some(Package { name: name.into(), version: version.into(), ecosystem: "Hex" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hex_entries() {
        let input = r#"%{
  "plug": {:hex, :plug, "1.14.0", "abc", [:mix], [{:mime, "~> 1.0", [hex: :mime, repo: "hexpm", optional: false]}], "hexpm", "def"},
  "forked": {:git, "https://github.com/a/forked.git", "abc123", []},
}"#;
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("plug", "1.14.0"));
    }
}
