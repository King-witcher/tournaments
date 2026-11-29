"use client";

import { useTranslations } from "next-intl";
import type { ReactNode, RefObject } from "react";
import { createPortal } from "react-dom";

import { useReturnFocus } from "@/shared/hooks/use-return-focus";
import { Modal } from "./carbon/modal";

type Props = {
  title: ReactNode;
  /** A informação (um link para copiar). */
  children: ReactNode;
  /** Fechou (X, Esc ou clique fora). O foco volta ao botão que abriu. */
  onClose: () => void;
  /** O botão que abriu, se o navegador não der foco a ele no clique; sem isso, quem tinha o foco. */
  returnFocusTo?: RefObject<HTMLElement | null>;
  /** O que recebe o foco ao abrir (seletor CSS); sem ele, o X. */
  selectorPrimaryFocus?: string;
  /**
   * `sm` (padrão) para texto curto; `md` para conteúdo largo (a tabela de um
   * gráfico); `lg` para uma imagem (ex.: uma captura de tela ampliada).
   */
  size?: "sm" | "md" | "lg";
};

/**
 * Modal só de informação, sem ação a confirmar: título, conteúdo e o X para
 * fechar (ex.: um link de convite, para copiar; com `size="lg"`, uma imagem
 * ampliada). Ao fechar, o foco
 * volta ao botão que abriu. Existe só enquanto aberto, fora da árvore (no
 * `body`): monte com `{link && <PassiveModal …>}`.
 */
export function PassiveModal(props: Props) {
  return createPortal(<OpenPassiveModal {...props} />, document.body);
}

function OpenPassiveModal({
  title,
  children,
  onClose,
  returnFocusTo,
  selectorPrimaryFocus,
  size = "sm",
}: Props) {
  const t = useTranslations("Common");
  const returnFocus = useReturnFocus(returnFocusTo);

  return (
    <Modal
      open
      passiveModal
      size={size}
      modalHeading={title}
      closeButtonLabel={t("close")}
      selectorPrimaryFocus={selectorPrimaryFocus}
      onRequestClose={() => {
        onClose();
        returnFocus();
      }}
    >
      {children}
    </Modal>
  );
}
