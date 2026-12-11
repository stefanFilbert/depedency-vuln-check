use crate::model::Package;

/// Parses gradle.lockfile lines like `com.google.guava:guava:31.1-jre=compileClasspath`.
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    Ok(contents
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let (name, version) = l.split('=').next()?.trim().rsplit_once(':')?;
            // "empty=..." lines have no coordinates; name must be group:artifact.
            name.contains(':').then(|| Package { name: name.into(), version: version.into(), ecosystem: "Maven" })
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lockfile() {
        let input = "# This is a Gradle generated file\ncom.google.guava:guava:31.1-jre=compileClasspath,runtimeClasspath\nempty=annotationProcessor\n";
        let got = parse(input).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!((got[0].name.as_str(), got[0].version.as_str()), ("com.google.guava:guava", "31.1-jre"));
    }
}
