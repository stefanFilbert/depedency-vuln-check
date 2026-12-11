use crate::model::Package;

/// Parses stack.yaml.lock `hackage: name-1.2.3@sha256:...` entries (extra-deps; snapshot packages are not listed there).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    Ok(contents
        .lines()
        .filter_map(|line| {
            let spec = line.trim().strip_prefix("hackage: ")?.split('@').next()?;
            let (name, version) = spec.rsplit_once('-')?;
            version.starts_with(|c: char| c.is_ascii_digit()).then(|| Package {
                name: name.into(),
                version: version.into(),
                ecosystem: "Hackage",
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hackage_entries() {
        let input = "packages:\n- completed:\n    hackage: acme-missiles-0.3@sha256:abc,123\n    pantry-tree:\n      sha256: def\n  original:\n    hackage: acme-missiles-0.3\nsnapshots:\n- completed:\n    url: https://x\n";
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["acme-missiles@0.3", "acme-missiles@0.3"]); // main.rs dedups
    }
}
