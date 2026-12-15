import { motion } from "framer-motion";
import { ArrowRight } from "lucide-react";

type Props = {
  onStart: () => void;
};

export function WelcomeView({ onStart }: Props) {
  return (
    <div className="onboarding-screen">
      <motion.div
        className="onboarding-card"
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4 }}
      >
        <div className="logo-row">
          <div className="brand-mark">SL</div>
          <div>
            <strong>Stillk Lens</strong>
            <div className="muted" style={{ fontFamily: "var(--font-mono)" }}>
              local-first · open source minded
            </div>
          </div>
        </div>

        <h2>Bem-vindo.</h2>
        <p className="lede">
          Analise repositórios no seu computador. O código fica aqui — sem
          sync automático, sem conta obrigatória.
        </p>

        <div className="repo-drop">
          <strong>Próximo passo</strong>
          <p className="muted">
            Crie um workspace (até 2 pessoas) e depois adicione pastas/repos
            como projetos.
          </p>
        </div>

        <ul className="onboarding-steps">
          <li>
            <span className="step-num">01</span>
            Criar workspace local
          </li>
          <li>
            <span className="step-num">02</span>
            Convidar até 2 pessoas (e-mails locais por enquanto)
          </li>
          <li>
            <span className="step-num">03</span>
            Abrir repositórios e rodar análise estática
          </li>
        </ul>

        <div className="actions">
          <button type="button" className="btn btn-primary" onClick={onStart}>
            Começar
            <ArrowRight size={16} />
          </button>
        </div>
      </motion.div>
    </div>
  );
}
