use crate::model::Package;

/// Parses the GEM section of Gemfile.lock (GIT and PATH gems are not rubygems.org releases).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let mut section = "";
    let mut packages = Vec::new();
    for line in contents.lines() {
        if !line.starts_with(' ') {
            section = line.trim();
            continue;
        }
        // Gems sit at 4 spaces; their own requirements at 6.
        let Some(spec) = line.strip_prefix("    ").filter(|s| section == "GEM" && !s.starts_with(' ')) else { continue };
        let Some((name, version)) = spec.trim_end().strip_suffix(')').and_then(|s| s.split_once(" (")) else { continue };
        // Platform gems: "nokogiri (1.16.0-x86_64-linux)"; RubyGems prereleases use ".", never "-".
        let version = version.split('-').next().unwrap_or(version);
        packages.push(Package { name: name.into(), version: version.into(), ecosystem: "RubyGems" });
    }
    Ok(packages)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gem_section() {
        let input = "GIT\n  remote: https://x\n  specs:\n    forked (1.0.0)\n\nGEM\n  remote: https://rubygems.org/\n  specs:\n    nokogiri (1.16.0-x86_64-linux)\n      racc (~> 1.4)\n    rack (2.2.3)\n\nPLATFORMS\n  ruby\n";
        let got: Vec<_> = parse(input).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect();
        assert_eq!(got, ["nokogiri@1.16.0", "rack@2.2.3"]);
    }
}
