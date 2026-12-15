from stillk_engine.cli.rpc import process_line


def test_ping() -> None:
    line = '{"jsonrpc":"2.0","id":"1","method":"ping","params":{"message":"hello"}}'
    response = process_line(line)
    assert response is not None
    assert response["id"] == "1"
    assert response["result"]["message"] == "hello"
    assert "engine_version" in response["result"]


def test_version_method() -> None:
    line = '{"jsonrpc":"2.0","id":2,"method":"version","params":{}}'
    response = process_line(line)
    assert response is not None
    assert response["result"]["protocol_version"] == "0.1.0"


def test_method_not_found() -> None:
    line = '{"jsonrpc":"2.0","id":"x","method":"nope","params":{}}'
    response = process_line(line)
    assert response is not None
    assert response["error"]["code"] == -32601


def test_parse_error() -> None:
    response = process_line("{not-json")
    assert response is not None
    assert response["error"]["code"] == -32700
