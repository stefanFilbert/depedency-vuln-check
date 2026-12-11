pub mod uv_lock;
pub mod poetry_lock;
pub mod pipfile_lock;
pub mod pdm_lock;
pub mod pylock_toml;
pub mod requirements_txt;

use crate::model::Package;

/// Turns TOML package tables into PyPI packages, skipping those `keep` rejects and those without a version.
fn from_toml(tables: Vec<toml::Value>, keep: impl Fn(&toml::Value) -> bool) -> Vec<Package> {
    tables
        .iter()
        .filter(|t| keep(t))
        .filter_map(|t| {
            Some(Package {
                name: t.get("name")?.as_str()?.into(),
                version: t.get("version")?.as_str()?.into(),
                ecosystem: "PyPI",
            })
        })
        .collect()
}
