use super::split_at_version;
use crate::model::Package;
use crate::parsers::yaml_key;

/// Parses pnpm-lock.yaml (lockfileVersion 5, 6 and 9).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let v5 = contents
        .lines()
        .find_map(|l| l.strip_prefix("lockfileVersion:"))
        .is_some_and(|v| v.trim().trim_matches('\'').starts_with('5'));
    let mut in_packages = false;
    let mut packages = Vec::new();
    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if !line.starts_with(' ') {
            in_packages = line.trim_end() == "packages:";
            continue;
        }
        let Some(key) = yaml_key(line, 2).filter(|_| in_packages) else { continue };
        let key = key.trim_start_matches('/');
        let parsed = if v5 {
            // v5: "/@scope/name/1.0.0_peer@2.0.0"
            key.rsplit_once('/').map(|(n, v)| (n, v.split('_').next().unwrap_or(v)))
        } else {
            // v6/v9: "/name@1.0.0(peer@2.0.0)"
            split_at_version(key.split('(').next().unwrap_or(key))
        };
        // Skips git, tarball, file: and link: entries, whose "version" is not a registry version.
        if let Some((name, version)) = parsed.filter(|(_, v)| v.starts_with(|c: char| c.is_ascii_digit())) {
            packages.push(Package { name: name.into(), version: version.into(), ecosystem: "npm" });
        }
    }
    Ok(packages)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(s: &str) -> Vec<String> {
        parse(s).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect()
    }

    #[test]
    fn parses_v5_v6_v9() {
        let v5 = "lockfileVersion: 5.4\n\npackages:\n\n  /@babel/core/7.24.0_react@18.0.0:\n    resolution: {integrity: x}\n  github.com/a/b/abc123:\n    name: b\n";
        let v6 = "lockfileVersion: '6.0'\n\npackages:\n\n  /string_decoder@1.3.0:\n    resolution: {integrity: x}\n  /react-dom@18.2.0(react@18.2.0):\n    dependencies:\n      react: 18.2.0\n";
        let v9 = "lockfileVersion: '9.0'\n\nimporters:\n\n  .:\n    dependencies: {}\n\npackages:\n\n  '@babel/core@7.24.0':\n    resolution: {integrity: x}\n\nsnapshots:\n\n  '@babel/core@7.24.0': {}\n";
        assert_eq!(ids(v5), ["@babel/core@7.24.0"]);
        assert_eq!(ids(v6), ["string_decoder@1.3.0", "react-dom@18.2.0"]);
        assert_eq!(ids(v9), ["@babel/core@7.24.0"]);
    }
}
