from pathlib import Path

from stillk_engine.application.analyze import analyze_project
from stillk_engine.application.impact import impact_query

FIXTURES = Path(__file__).parent / "fixtures"
PYTHON_FIXTURE = FIXTURES / "sample_app"
GO_FIXTURE = FIXTURES / "sample_go"


def test_analyze_extracts_django_model_and_functions() -> None:
    result = analyze_project(str(PYTHON_FIXTURE))
    kinds = {e["kind"] for e in result["entities"]}
    assert "django_model" in kinds or "class" in kinds
    names = {e["name"] for e in result["entities"]}
    assert "Product" in names
    assert "apply_discount" in names
    assert result["stats"]["entity_count"] > 0
    assert result["documents"]
    assert "python" in (result["languages"].get("languages") or [])


def test_analyze_extracts_go_types_and_functions() -> None:
    result = analyze_project(str(GO_FIXTURE))
    languages = result["languages"].get("languages") or []
    assert "go" in languages
    assert result["languages"].get("primary") == "go"

    names = {e["name"] for e in result["entities"]}
    assert "User" in names
    assert "ID" in names
    assert "Amount" in names
    assert "Greeter" in names
    assert "Mapper" in names
    assert "price" not in names  # multiline type-group continuation
    assert "Stack" in names

    user = next(e for e in result["entities"] if e["name"] == "User" and e["kind"] == "class")
    assert user["line_end"] > user["line_start"]
    assert "NewUser" in names
    assert "Greet" in names
    assert "Push" in names
    assert "ApplyDiscount" in names
    assert "MapValues" in names
    assert "main" in names

    kinds = {e["kind"] for e in result["entities"]}
    assert "class" in kinds
    assert "function" in kinds
    assert "method" in kinds
    assert "external_module" in kinds

    modules = {
        e["qualified_name"]: e
        for e in result["entities"]
        if e["kind"] == "module" and not e["payload"].get("manifest")
    }
    assert "example.com/shop/handlers" in modules
    assert modules["example.com/shop/handlers"]["name"] == "handlers"

    # Internal Go import resolves exactly (not by fuzzy suffix).
    internal_imports = [
        e
        for e in result["edges"]
        if e["edge_type"] == "imports" and e["payload"].get("name") == "example.com/shop/handlers"
    ]
    assert internal_imports
    assert internal_imports[0]["payload"].get("external") is False
    assert internal_imports[0]["to_id"] == modules["example.com/shop/handlers"]["id"]

    external = {e["qualified_name"] for e in result["entities"] if e["kind"] == "external_module"}
    assert "github.com/gin-gonic/gin" in external
    assert "strings" in external
    assert "fmt" in external

    map_values = next(e for e in result["entities"] if e["name"] == "MapValues")
    assert map_values["line_end"] > map_values["line_start"]

    assert result["stats"]["entity_count"] > 0
    assert result["documents"]
    assert result["graph"]["nodes"]


def test_impact_finds_preco_usages() -> None:
    analysis = analyze_project(str(PYTHON_FIXTURE))
    report = impact_query(
        target_qualified_name="preco",
        change_kind="field_change",
        analysis=analysis,
    )
    assert report["files"]
    assert "preco" in report["summary"]


def test_analyze_skips_go_mod_symlink_into_denied_file(tmp_path: Path) -> None:
    project = tmp_path / "proj"
    secrets = project / "secrets"
    secrets.mkdir(parents=True)
    (secrets / ".env").write_text("SECRET=1\nmodule leak.example\n", encoding="utf-8")
    (project / "main.go").write_text("package main\n\nfunc main() {}\n", encoding="utf-8")
    (project / "go.mod").symlink_to(secrets / ".env")

    result = analyze_project(str(project))
    external = {e["qualified_name"] for e in result["entities"] if e["kind"] == "external_module"}
    assert "leak.example" not in external
    assert not any(e["file_path"] == "go.mod" for e in result["entities"])


def test_impact_finds_go_name_usages() -> None:
    analysis = analyze_project(str(GO_FIXTURE))
    report = impact_query(
        target_qualified_name="ApplyDiscount",
        change_kind="symbol_change",
        analysis=analysis,
    )
    assert report["files"] or report["summary"]
