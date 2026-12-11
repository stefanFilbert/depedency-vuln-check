use crate::model::Package;
use crate::parsers;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub type Parser = fn(&str) -> Result<Vec<Package>, String>;

const SKIP_DIRS: &[&str] = &["node_modules", ".git", "target", "vendor"];

/// Add new lockfile formats here.
fn parser_for(file_name: &str) -> Option<Parser> {
    use parsers::*;
    Some(match file_name {
        "package-lock.json" | "npm-shrinkwrap.json" => npm::package_lock::parse,
        "yarn.lock" => npm::yarn_lock::parse,
        "pnpm-lock.yaml" => npm::pnpm_lock::parse,
        "bun.lock" => npm::bun_lock::parse,
        "Pipfile.lock" => pypi::pipfile_lock::parse,
        "poetry.lock" => pypi::poetry_lock::parse,
        "uv.lock" => pypi::uv_lock::parse,
        "pdm.lock" => pypi::pdm_lock::parse,
        n if n.starts_with("pylock.") && n.ends_with(".toml") => pypi::pylock_toml::parse,
        n if n.starts_with("requirements") && n.ends_with(".txt") => pypi::requirements_txt::parse,
        "gradle.lockfile" => maven::gradle_lockfile::parse,
        "buildscript-gradle.lockfile" => maven::buildscript_gradle_lockfile::parse,
        "verification-metadata.xml" => maven::verification_metadata::parse,
        "pom.xml" => maven::pom_xml::parse,
        "go.mod" => go::go_mod::parse,
        "Cargo.lock" => crates_io::cargo_lock::parse,
        "composer.lock" => packagist::composer_lock::parse,
        "Gemfile.lock" | "gems.locked" => rubygems::gemfile_lock::parse,
        "packages.lock.json" => nuget::packages_lock_json::parse,
        "packages.config" => nuget::packages_config::parse,
        n if n.ends_with(".deps.json") => nuget::deps_json::parse,
        "pubspec.lock" => pub_dev::pubspec_lock::parse,
        "package_config.json" => pub_dev::package_config_json::parse,
        "mix.lock" => hex::mix_lock::parse,
        "conan.lock" => conan::conan_lock::parse,
        "cabal.project.freeze" => hackage::cabal_freeze::parse,
        "stack.yaml.lock" => hackage::stack_yaml_lock::parse,
        "renv.lock" => cran::renv_lock::parse,
        _ => return None,
    })
}

/// Returns every known lockfile under `path` (or `path` itself if it is a lockfile).
pub fn find(path: &Path) -> io::Result<Vec<(PathBuf, Parser)>> {
    let mut found = Vec::new();
    if path.is_file() {
        if let Some(parser) = path.file_name().and_then(|n| n.to_str()).and_then(parser_for) {
            found.push((path.to_path_buf(), parser));
        }
    } else {
        walk(path, &mut found)?;
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(found)
}

fn walk(dir: &Path, found: &mut Vec<(PathBuf, Parser)>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_str().unwrap_or_default();
        // file_type() does not follow symlinks, so symlink loops can't recurse forever.
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            if !SKIP_DIRS.contains(&name) {
                walk(&entry.path(), found)?;
            }
        } else if file_type.is_file() {
            if let Some(parser) = parser_for(name) {
                found.push((entry.path(), parser));
            }
        }
    }
    Ok(())
}
