use crate::model::Package;

/// Parses the `require` directives of go.mod (single-line and block form).
// shortcut: ignores `replace` directives, so a replaced module is checked at its required version; apply replaces if that causes false hits.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let mut in_require = false;
    let mut packages = Vec::new();
    for line in contents.lines() {
        let line = line.split("//").next().unwrap_or("").trim();
        let spec = if in_require {
            if line == ")" {
                in_require = false;
                continue;
            }
            line
        } else if line.replace(' ', "") == "require(" {
            in_require = true;
            continue;
        } else if let Some(spec) = line.strip_prefix("require ") {
            spec
        } else {
            continue;
        };
        let mut parts = spec.split_whitespace();
        if let (Some(name), Some(version)) = (parts.next(), parts.next()) {
            // OSV's Go versions have no "v" prefix.
            packages.push(Package { name: name.into(), version: version.trim_start_matches('v').into(), ecosystem: "Go" });
        }
    }
    Ok(packages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_requires() {
        let input = "module example.com/app\n\ngo 1.21\n\nrequire golang.org/x/net v0.7.0\n\nrequire (\n\tgithub.com/gin-gonic/gin v1.9.0\n\tgolang.org/x/text v0.3.7 // indirect\n)\n\nreplace (\n\tfoo v1.0.0 => bar v1.0.0\n)\n";
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["golang.org/x/net@0.7.0", "github.com/gin-gonic/gin@1.9.0", "golang.org/x/text@0.3.7"]);
    }
}
