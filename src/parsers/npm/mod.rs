pub mod package_lock;
pub mod yarn_lock;
pub mod pnpm_lock;
pub mod bun_lock;

/// Splits "name@version"; a scoped name keeps its leading "@" ("@babel/core@7.0.0").
pub fn split_at_version(spec: &str) -> Option<(&str, &str)> {
    let i = spec.get(1..)?.find('@')? + 1;
    Some((&spec[..i], &spec[i + 1..]))
}
