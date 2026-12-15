from stillk_contracts import PingParams, PingResult, PROTOCOL_VERSION
from stillk_contracts.schema_export import export_schemas


def test_ping_roundtrip() -> None:
    params = PingParams(message="hello")
    result = PingResult(message=params.message, engine_version="0.1.0")
    assert result.model_dump()["message"] == "hello"


def test_schema_export_contains_ping() -> None:
    schemas = export_schemas()
    assert "PingParams" in schemas
    assert "PingResult" in schemas
    assert PROTOCOL_VERSION == "0.1.0"
