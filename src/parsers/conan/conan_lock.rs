use crate::model::Package;
use serde_json::Value;

/// Parses conan.lock, both Conan 2 ("requires" lists) and Conan 1 ("graph_lock" nodes).
pub fn parse(contents: &str) -> Result<Vec<Package>, String> {
    let json: Value = serde_json::from_str(contents).map_err(|e| e.to_string())?;
    let v2 = ["requires", "build_requires", "python_requires"].iter().filter_map(|k| json[k].as_array()).flatten();
    let v1 = json["graph_lock"]["nodes"].as_object().into_iter().flat_map(|nodes| nodes.values()).map(|n| &n["ref"]);
    Ok(v2.chain(v1).filter_map(|r| parse_ref(r.as_str()?)).collect())
}

/// "zlib/1.2.13@user/channel#rev%timestamp" -> zlib 1.2.13
fn parse_ref(reference: &str) -> Option<Package> {
    let reference = reference.split(['#', '@']).next()?;
    let (name, version) = reference.split_once('/')?;
    Some(Package { name: name.into(), version: version.into(), ecosystem: "ConanCenter" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_v1_and_v2() {
        let v2 = r#"{"version": "0.5", "requires": ["zlib/1.2.13#abc%1690000000.0"], "build_requires": ["cmake/3.27.0#def"]}"#;
        let v1 = r#"{"graph_lock": {"nodes": {"0": {"path": "conanfile.py"}, "1": {"ref": "openssl/1.1.1k@_/_#rev"}}}}"#;
        let ids = |s| parse(s).unwrap().into_iter().map(|p| format!("{}@{}", p.name, p.version)).collect::<Vec<_>>();
        assert_eq!(ids(v2), ["zlib@1.2.13", "cmake@3.27.0"]);
        assert_eq!(ids(v1), ["openssl@1.1.1k"]);
    }
}
