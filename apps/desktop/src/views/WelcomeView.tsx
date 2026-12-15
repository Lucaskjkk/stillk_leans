import { motion } from "framer-motion";
import { ArrowRight } from "lucide-react";
import { BrandLogo } from "../components/BrandLogo";

type Props = {
  onStart: () => void;
};

const ease = [0.22, 1, 0.36, 1] as const;

export function WelcomeView({ onStart }: Props) {
  return (
    <div className="onboarding-screen welcome-screen">
      <motion.div
        className="onboarding-card welcome-card"
        initial={{ opacity: 0, y: 18, scale: 0.98 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        transition={{ duration: 0.55, ease }}
      >
        <div className="window-chrome">
          <span className="traffic r" />
          <span className="traffic y" />
          <span className="traffic g" />
          <span className="title">stillk-lens · welcome</span>
        </div>

<<<<<<< HEAD
        <div className="onboarding-body welcome-body">
          <motion.div
            className="logo-row welcome-brand"
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.12, duration: 0.5, ease }}
          >
            <div className="brand-mark brand-mark-logo welcome-logo">
              <BrandLogo size={72} />
=======
        <div className="onboarding-body">
          <div className="logo-row">
            <div className="brand-mark">SL</div>
            <div>
              <strong>Stillk Lens</strong>
              <div className="muted">open source minded · local-first</div>
>>>>>>> 4d478f3 (refactor(desktop): atualizar tipografia e simplificar o design da interface do usuário)
            </div>
            <strong>Stillk Lens</strong>
          </motion.div>

          <motion.h2
            initial={{ opacity: 0, y: 14 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.22, duration: 0.55, ease }}
          >
            Infraestrutura de conhecimento para deixar seu time{" "}
            <span className="accent">mais nítido</span>
          </motion.h2>

<<<<<<< HEAD
          <motion.div
            className="welcome-actions"
            initial={{ opacity: 0, y: 16 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.36, duration: 0.55, ease }}
          >
            <button
              type="button"
              className="btn btn-primary welcome-start-btn"
              onClick={onStart}
            >
              Começar grátis
              <ArrowRight size={22} />
            </button>
          </motion.div>
=======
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
              Começar
              <ArrowRight size={15} />
            </button>
          </div>
>>>>>>> 4d478f3 (refactor(desktop): atualizar tipografia e simplificar o design da interface do usuário)
        </div>
      </motion.div>
    </div>
  );
}
