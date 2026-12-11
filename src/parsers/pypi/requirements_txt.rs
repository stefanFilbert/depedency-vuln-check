use crate::model::Package;

/// Parses requirements.txt. Only exact pins (`name==1.2.3`) are reported: a range has no single installed version.
// shortcut: does not follow `-r other.txt` includes; those files are found on their own only if named requirements*.txt.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    Ok(contents
        .lines()
        .filter_map(|line| {
            // Drop comments, env markers (`; python_version < "3.8"`) and line continuations.
            let line = line.split(" #").next()?.split(';').next()?.trim().trim_end_matches('\\').trim();
            if line.starts_with(['#', '-']) {
                return None; // options like -r, -e, --hash
            }
            let (name, version) = line.split_once("==")?;
            let version = version.split([',', ' ']).next()?.trim();
            // `===` arbitrary equality and `==1.*` wildcards are not a single version.
            if version.starts_with('=') || version.contains('*') || version.is_empty() {
                return None;
            }
            let name = name.split('[').next()?.trim(); // extras: requests[socks]
            Some(Package { name: normalize(name), version: version.into(), ecosystem: "PyPI" })
        })
        .collect())
}

/// PEP 503 name normalization: `Foo_Bar.baz` -> `foo-bar-baz`.
fn normalize(name: &str) -> String {
    name.to_lowercase().replace(['_', '.'], "-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pins_only() {
        let input = "# deps\n-r base.txt\nDjango==3.2.0 \\\n    --hash=sha256:abc\nrequests[socks]==2.25.0 ; python_version > \"3\"\nflask>=2.0\nzope.interface==5.*\nfoo===1.0\nruamel_yaml==0.17.0  # pinned\n";
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["django@3.2.0", "requests@2.25.0", "ruamel-yaml@0.17.0"]);
    }
}
