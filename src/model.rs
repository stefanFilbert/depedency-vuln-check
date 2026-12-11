#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub ecosystem: &'static str, // OSV ecosystem name, e.g. "npm", "PyPI", "crates.io".
}
