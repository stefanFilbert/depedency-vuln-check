use crate::model::Package;

/// Parses cabal.project.freeze `constraints: any.aeson ==2.0.3.0, ...`; flag constraints (`any.foo +bar`) are skipped.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let constraints = contents.split_once("constraints:").map_or("", |(_, c)| c);
    Ok(constraints
        .split(',')
        .filter_map(|c| {
            let (name, version) = c.trim().split_once(" ==")?;
            Some(Package {
                name: name.strip_prefix("any.").unwrap_or(name).into(),
                // The last constraint runs into the next field ("index-state: ...").
                version: version.split_whitespace().next()?.into(),
                ecosystem: "Hackage",
            })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_constraints() {
        let input = "active-repositories: hackage.haskell.org:merge\nconstraints: any.aeson ==2.0.3.0,\n             any.aeson +ordered-keymap,\n             any.zlib ==0.6.3.0\nindex-state: hackage.haskell.org 2024-01-01T00:00:00Z\n";
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["aeson@2.0.3.0", "zlib@0.6.3.0"]);
    }
}
