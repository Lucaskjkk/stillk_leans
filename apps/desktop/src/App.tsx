import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

type EnginePingResult = {
  message: string;
  engine_version: string;
};

function App() {
  const [message, setMessage] = useState("hello from desktop");
  const [result, setResult] = useState<string>("");
  const [error, setError] = useState<string>("");
  const [busy, setBusy] = useState(false);

  async function pingEngine() {
    setBusy(true);
    setError("");
    setResult("");
    try {
      const response = await invoke<EnginePingResult>("engine_ping", {
        message,
      });
      setResult(
        `Engine ${response.engine_version} replied: ${response.message}`,
      );
    } catch (err) {
      setError(String(err));
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="shell">
      <header className="hero">
        <p className="eyebrow">Stillk Lens</p>
        <h1>Foundation</h1>
        <p className="lede">
          Desktop-first analysis shell. Verify the Python engine sidecar with a
          JSON-RPC ping.
        </p>
      </header>

      <section className="panel">
        <label htmlFor="ping-input">Ping message</label>
        <div className="row">
          <input
            id="ping-input"
            value={message}
            onChange={(e) => setMessage(e.currentTarget.value)}
            disabled={busy}
          />
          <button type="button" onClick={pingEngine} disabled={busy}>
            {busy ? "Pinging…" : "Ping engine"}
          </button>
        </div>
        {result ? <p className="ok">{result}</p> : null}
        {error ? <p className="err">{error}</p> : null}
      </section>
    </main>
  );
}

export default App;
