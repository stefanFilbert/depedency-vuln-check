use crate::model::Package;
use serde_json::Value;

/// Parses package-lock.json / npm-shrinkwrap.json (lockfileVersion 2 and 3).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    // shortcut: lockfileVersion 1 (npm 6 and older) has no "packages" key, add it if anyone still needs it.
    let packages = json["packages"]
        .as_object()
        .ok_or("no \"packages\" key (lockfileVersion 1 is not supported)")?;

    Ok(packages
        .iter()
        .filter_map(|(path, info)| {
            // "" is the root project; "packages/x" without node_modules/ is a workspace member.
            let path_name = path.rsplit_once("node_modules/")?.1;
            // Linked workspace entries ("link": true) have no version and are not from the registry.
            let version = info["version"].as_str()?;
            // Aliased deps ("foo": "npm:lodash@4") store the real package name in "name".
            let name = info["name"].as_str().unwrap_or(path_name);
            Some(Package { name: name.into(), version: version.into(), ecosystem: "npm" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pkg(name: &str, version: &str) -> Package {
        Package { name: name.into(), version: version.into(), ecosystem: "npm" }
    }

    #[test]
    fn parses_v3_lockfile() {
        let input = r#"{
          "lockfileVersion": 3,
          "packages": {
            "": { "name": "my-app", "version": "1.0.0" },
            "node_modules/lodash": { "version": "4.17.15" },
            "node_modules/@babel/core": { "version": "7.24.0" },
            "node_modules/foo/node_modules/lodash": { "version": "4.17.21" },
            "node_modules/my-alias": { "name": "minimist", "version": "1.2.0" },
            "node_modules/my-workspace": { "resolved": "packages/ws", "link": true },
            "packages/ws": { "name": "my-workspace", "version": "0.0.1" }
          }
        }"#;
        let mut got = parse(input).unwrap();
        got.sort();
        assert_eq!(
            got,
            vec![
                pkg("@babel/core", "7.24.0"),
                pkg("lodash", "4.17.15"),
                pkg("lodash", "4.17.21"),
                pkg("minimist", "1.2.0"),
            ]
        );
    }

    #[test]
    fn rejects_v1_lockfile() {
        assert!(parse(r#"{"lockfileVersion": 1, "dependencies": {}}"#).is_err());
    }
}
