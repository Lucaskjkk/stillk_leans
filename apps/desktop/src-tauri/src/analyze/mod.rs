//! Native Stillk analysis engine (Rust).
//!
//! Replaces the Python RPC path for project analyze + impact queries.

pub mod deny;
pub mod docs;
pub mod fs;
pub mod go;
pub mod graph;
pub mod impact;
pub mod models;
pub mod project;
pub mod python;

pub use impact::impact_query;
pub use project::analyze_project;

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn fixtures_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../engine/tests/fixtures")
    }

    #[test]
    fn analyzes_python_fixture() {
        let root = fixtures_root().join("sample_app");
        let result = analyze_project(&root.to_string_lossy(), &[]).expect("analyze");
        let entities = result.get("entities").and_then(|v| v.as_array()).unwrap();
        let names: Vec<_> = entities
            .iter()
            .filter_map(|e| e.get("name").and_then(|v| v.as_str()))
            .collect();
        assert!(names.contains(&"Product"));
        assert!(names.contains(&"apply_discount"));
        assert_eq!(
            result
                .get("stats")
                .and_then(|s| s.get("engine"))
                .and_then(|v| v.as_str()),
            Some("rust")
        );
    }

    #[test]
    fn analyzes_go_fixture() {
        let root = fixtures_root().join("sample_go");
        let result = analyze_project(&root.to_string_lossy(), &[]).expect("analyze");
        let entities = result.get("entities").and_then(|v| v.as_array()).unwrap();
        let names: Vec<_> = entities
            .iter()
            .filter_map(|e| e.get("name").and_then(|v| v.as_str()))
            .collect();
        assert!(names.contains(&"User"));
        assert!(names.contains(&"NewUser"));
        assert!(names.contains(&"ApplyDiscount"));
        assert!(names.contains(&"main"));
        let langs = result
            .get("languages")
            .and_then(|v| v.get("languages"))
            .and_then(|v| v.as_array())
            .unwrap();
        assert!(langs.iter().any(|v| v.as_str() == Some("go")));
    }
}
