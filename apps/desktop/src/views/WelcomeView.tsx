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

        <div className="onboarding-body welcome-body">
          <motion.div
            className="logo-row welcome-brand"
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.12, duration: 0.5, ease }}
          >
            <div className="brand-mark brand-mark-logo welcome-logo">
              <BrandLogo size={56} />
            </div>
            <div>
              <strong>Stillk Lens</strong>
            </div>
          </motion.div>

          <motion.h2
            initial={{ opacity: 0, y: 14 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ delay: 0.22, duration: 0.55, ease }}
          >
            Infraestrutura de conhecimento para deixar seu time{" "}
            <span className="accent">mais nítido</span>
          </motion.h2>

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
        </div>
      </motion.div>
    </div>
  );
}
