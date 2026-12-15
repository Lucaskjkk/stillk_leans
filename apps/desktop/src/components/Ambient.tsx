export function Ambient() {
  return (
    <div className="ambient" aria-hidden>
      <div className="fc-grid" />
      <span className="fc-sparkle" style={{ top: "12%", left: "18%" }} />
      <span className="fc-sparkle" style={{ top: "22%", left: "62%" }} />
      <span className="fc-sparkle sm" style={{ top: "38%", left: "78%" }} />
      <span className="fc-sparkle" style={{ top: "58%", left: "28%" }} />
      <span className="fc-sparkle sm" style={{ top: "70%", left: "88%" }} />
      <span className="fc-sparkle" style={{ top: "8%", left: "88%" }} />
      <span className="fc-label" style={{ top: "16%", right: "6%" }}>
        [ ANALYZE ]
      </span>
      <span className="fc-label" style={{ bottom: "18%", left: "5%" }}>
        [ LOCAL OK ]
      </span>
      <span className="fc-label" style={{ bottom: "10%", right: "8%" }}>
        [ GRAPH ]
      </span>
    </div>
  );
}
