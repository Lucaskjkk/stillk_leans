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
    assert "NewUser" in names
    assert "Greet" in names
    assert "ApplyDiscount" in names
    assert "main" in names

    kinds = {e["kind"] for e in result["entities"]}
    assert "class" in kinds
    assert "function" in kinds
    assert "method" in kinds
    assert "external_module" in kinds

    external = {
        e["qualified_name"]
        for e in result["entities"]
        if e["kind"] == "external_module"
    }
    assert "github.com/gin-gonic/gin" in external
    assert "strings" in external or any(name.endswith("strings") for name in external)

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


def test_impact_finds_go_name_usages() -> None:
    analysis = analyze_project(str(GO_FIXTURE))
    report = impact_query(
        target_qualified_name="ApplyDiscount",
        change_kind="symbol_change",
        analysis=analysis,
    )
    assert report["files"] or report["summary"]
