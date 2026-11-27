"use client";

import { Chat } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useEffect, useRef, useState } from "react";

import { HeaderGlobalAction } from "@/shared/ui/carbon/ui-shell";
import { Toast } from "@/shared/ui/toast";
import { OPEN_FEEDBACK } from "../lib/open-feedback";
import styles from "./feedback-button.module.scss";
import { FeedbackDialog } from "./feedback-dialog";

/**
 * "Enviar feedback" na barra do cabeçalho, entre o sininho e a pessoa: abre
 * o formulário num Modal. Abaixo do `md` o botão some (o nome da pessoa não
 * caberia) e o item do painel da pessoa abre o mesmo Modal (`openFeedback`).
 * Enviado, o Modal fecha, o foco volta ao botão e o toast confirma (o envio
 * não muda a página, como o "copiado").
 */
export function FeedbackButton() {
  const t = useTranslations("Feedback");
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [sent, setSent] = useState(false);

  useEffect(() => {
    const show = () => {
      setSent(false);
      setOpen(true);
    };
    window.addEventListener(OPEN_FEEDBACK, show);
    return () => window.removeEventListener(OPEN_FEEDBACK, show);
  }, []);

  return (
    <>
      <HeaderGlobalAction
        ref={trigger}
        aria-label={t("action")}
        tooltipAlignment="end"
        isActive={open}
        className={styles.wideOnly}
        // Do IconButton por baixo: o invólucro da dica some junto.
        {...({ wrapperClasses: styles.wideOnly } as object)}
        onClick={() => {
          setSent(false);
          setOpen(true);
        }}
      >
        <Chat size={20} />
      </HeaderGlobalAction>
      {open && (
        <FeedbackDialog
          returnFocusTo={trigger}
          onClose={() => setOpen(false)}
          onSent={() => {
            setOpen(false);
            setSent(true);
            trigger.current?.focus();
          }}
        />
      )}
      <Toast open={sent} onClose={() => setSent(false)} title={t("sent")} />
    </>
  );
}
