use crate::model::Package;
use std::path::Path;

/// Prints the findings for one lockfile. Returns true if any package is vulnerable.
pub fn print(path: &Path, packages: &[Package], vulns: &[Vec<String>]) -> bool {
    let hits: Vec<_> = packages.iter().zip(vulns).filter(|(_, ids)| !ids.is_empty()).collect();
    println!("{}: {} packages, {} vulnerable", path.display(), packages.len(), hits.len());
    for (p, ids) in &hits {
        println!("  {}@{} ({})", p.name, p.version, p.ecosystem);
        for id in *ids {
            println!("    {id}  https://osv.dev/vulnerability/{id}");
        }
    }
    !hits.is_empty()
}
