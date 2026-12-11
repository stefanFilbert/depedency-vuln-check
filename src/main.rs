mod discover;
mod model;
mod osv;
mod parsers;
mod report;

use clap::Parser;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

/// Check a project's lockfiles for known vulnerabilities (via osv.dev).
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Project folder or a single lockfile
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Only check these OSV ecosystems, e.g. --only npm,PyPI (default: all)
    #[arg(long, value_delimiter = ',')]
    only: Vec<String>,
}

/// Exit codes: 0 = no vulns, 1 = vulns found, 2 = error (so CI never mistakes a failed scan for a clean one).
fn main() -> ExitCode {
    match run(&Args::parse()) {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &Args) -> Result<bool, Box<dyn Error>> {
    let files = discover::find(&args.path)?;
    if files.is_empty() {
        return Err(format!("no supported lockfiles found in {}", args.path.display()).into());
    }
    let mut any_vulnerable = false;
    let mut scanned = 0;
    for (path, parse) in files {
        let contents = fs::read_to_string(&path)?;
        let mut packages = parse(&contents).map_err(|e| format!("{}: {e}", path.display()))?;
        if !args.only.is_empty() {
            packages.retain(|p| args.only.iter().any(|o| o.eq_ignore_ascii_case(p.ecosystem)));
            if packages.is_empty() {
                continue; // lockfile belongs to a filtered-out ecosystem
            }
        }
        packages.sort();
        packages.dedup();
        let vulns = osv::query(&packages)?;
        any_vulnerable |= report::print(&path, &packages, &vulns);
        scanned += 1;
    }
    // A typo like --only nmp must not look like a clean scan.
    if scanned == 0 {
        return Err(format!("no lockfiles matched --only {}", args.only.join(",")).into());
    }
    Ok(any_vulnerable)
}
