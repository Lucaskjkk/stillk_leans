import { motion } from "framer-motion";
import { ArrowRight, Lock, ScanSearch, Users } from "lucide-react";

type Props = {
  onStart: () => void;
};

export function WelcomeView({ onStart }: Props) {
  return (
    <div className="onboarding-screen">
      <motion.div
        className="onboarding-card"
        initial={{ opacity: 0, y: 16, scale: 0.985 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        transition={{ duration: 0.45, ease: [0.22, 1, 0.36, 1] }}
      >
        <div className="window-chrome">
          <span className="traffic r" />
          <span className="traffic y" />
          <span className="traffic g" />
          <span className="title">stillk-lens · welcome</span>
        </div>

        <div className="onboarding-body">
          <div className="logo-row">
            <div className="brand-mark">SL</div>
            <div>
              <strong>Stillk Lens</strong>
              <div className="muted" style={{ fontFamily: "var(--font-mono)" }}>
                open source minded · local-first
              </div>
            </div>
          </div>

          <h2>
            Infraestrutura de conhecimento para deixar seu time{" "}
            <span className="accent">mais nítido</span>
          </h2>
          <p className="lede">
            Analise repositórios no seu Mac. Workspace leve, código privado,
            sem conta obrigatória — no espírito das ferramentas open source.
          </p>

          <div className="repo-drop">
            <strong>Começa local. Escala depois.</strong>
            <p className="muted">
              Workspace → até 2 pessoas → repos → grafo, docs e impacto.
            </p>
          </div>

          <ul className="onboarding-steps">
            <li>
              <span className="step-num">01</span>
              <Users size={14} color="var(--accent)" />
              Criar workspace local
            </li>
            <li>
              <span className="step-num">02</span>
              <Lock size={14} color="var(--accent)" />
              Convidar até 2 pessoas
            </li>
            <li>
              <span className="step-num">03</span>
              <ScanSearch size={14} color="var(--accent)" />
              Abrir repos e analisar
            </li>
          </ul>

          <div className="actions">
            <button type="button" className="btn btn-primary" onClick={onStart}>
              Começar grátis
              <ArrowRight size={15} />
            </button>
            <span className="badge accent">it&apos;s local-first</span>
          </div>
        </div>
      </motion.div>
    </div>
  );
}
