from pathlib import Path

from stillk_engine.application.analyze import analyze_project
from stillk_engine.application.impact import impact_query

FIXTURE = Path(__file__).parent / "fixtures" / "sample_app"


def test_analyze_extracts_django_model_and_functions() -> None:
    result = analyze_project(str(FIXTURE.parent))
    kinds = {e["kind"] for e in result["entities"]}
    assert "django_model" in kinds or "class" in kinds
    names = {e["name"] for e in result["entities"]}
    assert "Product" in names
    assert "apply_discount" in names
    assert result["stats"]["entity_count"] > 0
    assert result["documents"]


def test_impact_finds_preco_usages() -> None:
    analysis = analyze_project(str(FIXTURE.parent))
    report = impact_query(
        target_qualified_name="preco",
        change_kind="field_change",
        analysis=analysis,
    )
    assert report["files"]
    assert "preco" in report["summary"]
