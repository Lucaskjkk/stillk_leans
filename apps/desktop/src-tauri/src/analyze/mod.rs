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
pub mod rust;
pub mod sql;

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

    #[test]
    fn connects_files_in_each_language() {
        let python = analyze_project(&fixtures_root().join("sample_app").to_string_lossy(), &[])
            .expect("python");
        assert!(
            internal_link(&python, "services.py", "models.py"),
            "python import should land on models.py"
        );

        let go =
            analyze_project(&fixtures_root().join("sample_go").to_string_lossy(), &[]).expect("go");
        assert!(
            internal_link(&go, "main.go", "handlers/user.go"),
            "go import should land on the handlers package"
        );

        let rust_dir = std::env::temp_dir().join(format!("stillk-rust-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&rust_dir);
        std::fs::create_dir_all(rust_dir.join("src")).unwrap();
        std::fs::write(rust_dir.join("src/lib.rs"), "mod handlers;\nmod app;\n").unwrap();
        std::fs::write(rust_dir.join("src/handlers.rs"), "pub fn run() {}\n").unwrap();
        std::fs::write(
            rust_dir.join("src/app.rs"),
            "use crate::handlers::run;\npub fn start() { run(); }\n",
        )
        .unwrap();
        let rust = analyze_project(&rust_dir.to_string_lossy(), &[]).expect("rust");
        let _ = std::fs::remove_dir_all(&rust_dir);
        assert!(internal_link(&rust, "src/lib.rs", "src/handlers.rs"));
        assert!(internal_link(&rust, "src/lib.rs", "src/app.rs"));
        assert!(internal_link(&rust, "src/app.rs", "src/handlers.rs"));

        let sql_dir = std::env::temp_dir().join(format!("stillk-sql-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&sql_dir);
        std::fs::create_dir_all(&sql_dir).unwrap();
        std::fs::write(
            sql_dir.join("schema.sql"),
            "create table prices (id int);\n",
        )
        .unwrap();
        std::fs::write(sql_dir.join("report.sql"), "select id from prices;\n").unwrap();
        let sql = analyze_project(&sql_dir.to_string_lossy(), &[]).expect("sql");
        let _ = std::fs::remove_dir_all(&sql_dir);
        assert!(internal_link(&sql, "report.sql", "schema.sql"));

        let py_dir = std::env::temp_dir().join(format!("stillk-py-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&py_dir);
        std::fs::create_dir_all(py_dir.join("pkg")).unwrap();
        std::fs::write(py_dir.join("pkg/__init__.py"), "").unwrap();
        std::fs::write(py_dir.join("pkg/models.py"), "class Item:\n    pass\n").unwrap();
        std::fs::write(py_dir.join("pkg/app.py"), "from .models import Item\n").unwrap();
        let relative = analyze_project(&py_dir.to_string_lossy(), &[]).expect("relative python");
        let _ = std::fs::remove_dir_all(&py_dir);
        assert!(internal_link(&relative, "pkg/app.py", "pkg/models.py"));

        let go_dir = std::env::temp_dir().join(format!("stillk-gopkg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&go_dir);
        std::fs::create_dir_all(&go_dir).unwrap();
        std::fs::write(
            go_dir.join("go.mod"),
            "module example.com/demo\n\ngo 1.22\n",
        )
        .unwrap();
        std::fs::write(go_dir.join("a.go"), "package demo\nfunc A() {}\n").unwrap();
        std::fs::write(go_dir.join("b.go"), "package demo\nfunc B() {}\n").unwrap();
        let same_pkg = analyze_project(&go_dir.to_string_lossy(), &[]).expect("go package");
        let _ = std::fs::remove_dir_all(&go_dir);
        assert!(internal_link(&same_pkg, "a.go", "b.go"));
    }

    fn internal_link(
        result: &serde_json::Map<String, serde_json::Value>,
        from: &str,
        to: &str,
    ) -> bool {
        let entities = result
            .get("entities")
            .and_then(|value| value.as_array())
            .cloned()
            .unwrap_or_default();
        let path_of = |id: &str| {
            entities.iter().find_map(|entity| {
                let entity_id = entity.get("id").and_then(|value| value.as_str())?;
                if entity_id != id {
                    return None;
                }
                entity
                    .get("file_path")
                    .and_then(|value| value.as_str())
                    .map(str::to_string)
            })
        };
        let matches =
            |path: &str, suffix: &str| path == suffix || path.ends_with(&format!("/{suffix}"));
        result
            .get("edges")
            .and_then(|value| value.as_array())
            .is_some_and(|edges| {
                edges.iter().any(|edge| {
                    let kind = edge.get("edge_type").and_then(|value| value.as_str());
                    let external = edge
                        .get("payload")
                        .and_then(|payload| payload.get("external"))
                        .and_then(|value| value.as_bool());
                    if kind != Some("imports") || external != Some(false) {
                        return false;
                    }
                    let left = edge
                        .get("from_id")
                        .and_then(|value| value.as_str())
                        .and_then(path_of)
                        .unwrap_or_default();
                    let right = edge
                        .get("to_id")
                        .and_then(|value| value.as_str())
                        .and_then(path_of)
                        .unwrap_or_default();
                    (matches(&left, from) && matches(&right, to))
                        || (matches(&left, to) && matches(&right, from))
                })
            })
    }
}
