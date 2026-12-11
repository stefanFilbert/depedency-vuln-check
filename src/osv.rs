use crate::model::Package;
use serde_json::{json, Value};
use std::error::Error;

const BATCH_URL: &str = "https://api.osv.dev/v1/querybatch";
const MAX_BATCH: usize = 1000; // OSV's limit on queries per batch request

/// Returns the vulnerability IDs for each package, in the same order as `packages`.
pub fn query(packages: &[Package]) -> Result<Vec<Vec<String>>, Box<dyn Error>> {
    let mut all = Vec::with_capacity(packages.len());
    for chunk in packages.chunks(MAX_BATCH) {
        let queries: Vec<Value> = chunk
            .iter()
            .map(|p| json!({ "package": { "name": p.name, "ecosystem": p.ecosystem }, "version": p.version }))
            .collect();
        let body: Value = ureq::post(BATCH_URL)
            .send_json(json!({ "queries": queries }))?
            .body_mut()
            .read_json()?;

        let results = body["results"].as_array().ok_or("OSV response has no \"results\"")?;
        // A mismatch would attach vulns to the wrong packages, so fail instead.
        if results.len() != chunk.len() {
            return Err(format!("OSV returned {} results for {} queries", results.len(), chunk.len()).into());
        }
        // shortcut: ignores "next_page_token", so a package with very many vulns may list only the first page; follow the token if that shows up.
        for r in results {
            let ids = r["vulns"]
                .as_array()
                .map(|vs| vs.iter().filter_map(|v| v["id"].as_str().map(String::from)).collect())
                .unwrap_or_default();
            all.push(ids);
        }
    }
    Ok(all)
}
