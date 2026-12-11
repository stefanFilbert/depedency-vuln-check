use super::split_at_version;
use crate::model::Package;

/// Ranges that do not come from the npm registry.
const NON_REGISTRY: &[&str] = &["workspace:", "link:", "file:", "portal:", "exec:", "git", "http", "github:"];

/// Parses yarn.lock, both classic (v1) and berry (v2+).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let mut packages = Vec::new();
    let mut name = None;
    for line in contents.lines() {
        if !line.starts_with([' ', '#']) && line.ends_with(':') {
            // Header like `"lodash@^4.17.15", lodash@^4.17.20:`; every spec names the same package.
            let spec = line.trim_end_matches(':').split(',').next().unwrap_or("").trim().trim_matches('"');
            name = registry_name(spec);
        } else if let Some(n) = &name {
            let field = line.trim_start();
            // v1 writes `version "1.0.0"`, berry writes `version: 1.0.0`.
            if let Some(v) = field.strip_prefix("version ").or_else(|| field.strip_prefix("version: ")) {
                packages.push(Package { name: n.clone(), version: v.trim_matches('"').into(), ecosystem: "npm" });
                name = None;
            }
        }
    }
    Ok(packages)
}

fn registry_name(spec: &str) -> Option<String> {
    let (name, range) = split_at_version(spec)?;
    let range = range.strip_prefix("npm:").unwrap_or(range);
    // Alias `my-alias@npm:lodash@^4` installs lodash.
    if let Some((real, _)) = split_at_version(range) {
        return Some(real.into());
    }
    (!NON_REGISTRY.iter().any(|p| range.starts_with(p))).then(|| name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_v1_and_berry() {
        let v1 = r#"# yarn lockfile v1

"@babel/core@^7.0.0", "@babel/core@^7.1.0":
  version "7.24.0"
  resolved "https://registry.yarnpkg.com/x"

my-alias@npm:minimist@^1:
  version "1.2.0"

foo@git+https://github.com/a/foo.git:
  version "1.0.0"
"#;
        let berry = r#"__metadata:
  version: 8

"lodash@npm:^4.17.15, lodash@npm:^4.17.20":
  version: 4.17.15

"my-app@workspace:.":
  version: 0.0.0-use.local
"#;
        let names = |s| parse(s).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect::<Vec<_>>();
        assert_eq!(names(v1), ["@babel/core@7.24.0", "minimist@1.2.0"]);
        assert_eq!(names(berry), ["lodash@4.17.15"]);
    }
}
