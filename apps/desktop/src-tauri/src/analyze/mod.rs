//! Native Stillk analysis engine (Rust).
//!
//! Replaces the Python RPC path for project analyze + impact queries.

pub mod deny;
pub mod docs;
pub mod fs;
pub mod go;
pub mod graph;
pub mod impact;
pub mod javascript;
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
        assert!(names.contains(&"price_report"));
        let price_report = entities
            .iter()
            .find(|e| e.get("name").and_then(|v| v.as_str()) == Some("price_report"))
            .expect("price_report");
        assert_eq!(
            price_report
                .get("payload")
                .and_then(|p| p.get("docstring"))
                .and_then(|v| v.as_str())
                .map(|s| s.starts_with("Build a simple price report")),
            Some(true)
        );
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
        let names: std::collections::HashSet<_> = entities
            .iter()
            .filter_map(|e| e.get("name").and_then(|v| v.as_str()))
            .collect();
        assert!(names.contains("User"));
        assert!(names.contains("ID"));
        assert!(names.contains("Amount"));
        assert!(names.contains("Greeter"));
        assert!(names.contains("Mapper"));
        assert!(!names.contains("price")); // multiline type-group continuation
        assert!(!names.contains("Name")); // struct field, not a type
        assert!(names.contains("Stack"));
        assert!(names.contains("NewUser"));
        assert!(names.contains("ApplyDiscount"));
        assert!(names.contains("MapValues"));
        assert!(names.contains("main"));
        let user = entities
            .iter()
            .find(|e| {
                e.get("name").and_then(|v| v.as_str()) == Some("User")
                    && e.get("kind").and_then(|v| v.as_str()) == Some("class")
            })
            .expect("User");
        let start = user.get("line_start").and_then(|v| v.as_u64()).unwrap();
        let end = user.get("line_end").and_then(|v| v.as_u64()).unwrap();
        assert!(end > start);
        let map_values = entities
            .iter()
            .find(|e| e.get("name").and_then(|v| v.as_str()) == Some("MapValues"))
            .expect("MapValues");
        assert!(
            map_values.get("line_end").and_then(|v| v.as_u64()).unwrap()
                > map_values
                    .get("line_start")
                    .and_then(|v| v.as_u64())
                    .unwrap(),
            "MapValues body should be found despite return type"
        );
        let langs = result
            .get("languages")
            .and_then(|v| v.get("languages"))
            .and_then(|v| v.as_array())
            .unwrap();
        assert!(langs.iter().any(|v| v.as_str() == Some("go")));
    }

    #[test]
    fn analyzes_node_typescript_fixture() {
        let root = fixtures_root().join("sample_node");
        let result = analyze_project(&root.to_string_lossy(), &[]).expect("analyze");
        let entities = result.get("entities").and_then(|v| v.as_array()).unwrap();
        let names: std::collections::HashSet<_> = entities
            .iter()
            .filter_map(|e| e.get("name").and_then(|v| v.as_str()))
            .collect();
        assert!(names.contains("ProductCard"));
        assert!(names.contains("HomePage"));
        assert!(names.contains("applyDiscount"));
        assert!(names.contains("formatPrice"));
        assert!(names.contains("TAX_RATE"));
        assert!(names.contains("GET"));
        assert!(names.contains("next"));
        assert!(names.contains("react"));
        assert!(names.contains("Counter"));
        assert!(names.contains("describeWidget"));
        assert!(names.contains("identity"));
        assert!(names.contains("load"));
        assert!(names.contains("render"));
        assert!(entities.iter().any(|e| {
            e.get("name").and_then(|v| v.as_str()) == Some("render")
                && e.get("kind").and_then(|v| v.as_str()) == Some("method")
        }));

        let product = entities
            .iter()
            .find(|e| {
                e.get("name").and_then(|v| v.as_str()) == Some("ProductCard")
                    && e.get("kind").and_then(|v| v.as_str()) == Some("function")
            })
            .expect("ProductCard function");
        assert_eq!(
            product
                .get("payload")
                .and_then(|p| p.get("is_react_component"))
                .and_then(|v| v.as_bool()),
            Some(true)
        );
        let tax = entities
            .iter()
            .find(|e| {
                e.get("name").and_then(|v| v.as_str()) == Some("TAX_RATE")
                    && e.get("kind").and_then(|v| v.as_str()) == Some("variable")
            })
            .expect("TAX_RATE variable");
        assert_eq!(
            tax.get("payload")
                .and_then(|p| p.get("binding"))
                .and_then(|v| v.as_str()),
            Some("const")
        );

        let langs = result
            .get("languages")
            .and_then(|v| v.get("languages"))
            .and_then(|v| v.as_array())
            .unwrap();
        assert!(langs.iter().any(|v| v.as_str() == Some("typescript")));

        let page_mod = entities
            .iter()
            .find(|e| {
                e.get("kind").and_then(|v| v.as_str()) == Some("module")
                    && e.get("file_path").and_then(|v| v.as_str()) == Some("app/page.tsx")
            })
            .expect("app/page.tsx module");
        assert_eq!(
            page_mod
                .get("payload")
                .and_then(|p| p.get("next_kind"))
                .and_then(|v| v.as_str()),
            Some("next_app_page")
        );
        let route_mod = entities
            .iter()
            .find(|e| {
                e.get("kind").and_then(|v| v.as_str()) == Some("module")
                    && e.get("file_path")
                        .and_then(|v| v.as_str())
                        .is_some_and(|p| p.ends_with("route.ts"))
            })
            .expect("route.ts module");
        assert_eq!(
            route_mod
                .get("payload")
                .and_then(|p| p.get("next_kind"))
                .and_then(|v| v.as_str()),
            Some("next_route_handler")
        );

        let edges = result.get("edges").and_then(|v| v.as_array()).unwrap();
        let internal = edges.iter().any(|e| {
            e.get("edge_type").and_then(|v| v.as_str()) == Some("imports")
                && e.get("payload")
                    .and_then(|p| p.get("external"))
                    .and_then(|v| v.as_bool())
                    == Some(false)
        });
        assert!(internal, "relative JS/TS imports should resolve internally");
    }

    #[test]
    fn keeps_other_languages_as_files() {
        let dir = std::env::temp_dir().join(format!("stillk-langs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(dir.join("schema.sql"), "create table prices (id int);\n").unwrap();
        let result = analyze_project(&dir.to_string_lossy(), &[]).expect("analyze");
        let _ = std::fs::remove_dir_all(&dir);
        let entities = result.get("entities").and_then(|v| v.as_array()).unwrap();
        let paths: Vec<_> = entities
            .iter()
            .filter_map(|e| e.get("file_path").and_then(|v| v.as_str()))
            .collect();
        assert!(paths.iter().any(|path| path.ends_with("main.rs")));
        assert!(paths.iter().any(|path| path.ends_with("schema.sql")));
        let langs = result
            .get("languages")
            .and_then(|v| v.get("languages"))
            .and_then(|v| v.as_array())
            .unwrap();
        let names: Vec<_> = langs.iter().filter_map(|v| v.as_str()).collect();
        assert!(names.contains(&"rust"));
        assert!(names.contains(&"sql"));
    }
}
