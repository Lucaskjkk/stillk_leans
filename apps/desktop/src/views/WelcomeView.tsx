import { motion } from "framer-motion";
import { ArrowRight, GitBranch, Lock, LogIn } from "lucide-react";
import { BrandLogo } from "../components/BrandLogo";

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
            <div className="brand-mark brand-mark-logo">
              <BrandLogo size={40} />
            </div>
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
            Entre com sua conta, conecte repos do GitHub ou Bitbucket e monte o
            workspace — análise local, código privado.
          </p>

          <div className="repo-drop">
            <strong>Login → repos → workspace.</strong>
            <p className="muted">
              Google, GitHub, Bitbucket/Jira ou GitLab. Depois você aponta o
              código remoto.
            </p>
          </div>

          <ul className="onboarding-steps">
            <li>
              <span className="step-num">01</span>
              <LogIn size={14} color="var(--accent)" />
              Entrar com provedor
            </li>
            <li>
              <span className="step-num">02</span>
              <GitBranch size={14} color="var(--accent)" />
              Inserir repos remotos
            </li>
            <li>
              <span className="step-num">03</span>
              <Lock size={14} color="var(--accent)" />
              Criar workspace local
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
