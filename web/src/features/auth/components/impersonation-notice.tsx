"use client";

import { useTranslations } from "next-intl";
import { useRef } from "react";
import { callApi } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import { ActionableNotification } from "@/shared/ui/actionable-notification";
import { LocalTime } from "@/shared/ui/local-time";
import styles from "./impersonation-notice.module.scss";

type Props = {
  /** A conta que a sessão aparenta. */
  name: string;
  write: boolean;
  /** Quando a sessão volta sozinha a ser do superadmin. */
  expiresAt: string;
};

/**
 * No topo de toda página, enquanto um superadmin vê o site como outra conta:
 * de quem é a conta, o modo e até quando, e "Voltar à minha conta". É a
 * `ActionableNotification` de baixo contraste com o papel `status`, que não
 * rouba o foco, sem fechar: some só ao voltar. Voltar recarrega a página
 * inteira na lista de contas (a conexão do tempo real era da conta vista).
 */
export function ImpersonationNotice({ name, write, expiresAt }: Props) {
  const t = useTranslations("Auth.impersonation");
  const leaving = useRef(false);

  const goBack = async () => {
    if (leaving.current) return;
    leaving.current = true;
    const outcome = await callApi(api.DELETE("/auth/impersonation"));
    if (outcome.ok) window.location.assign("/admin/accounts");
    else leaving.current = false;
  };

  return (
    <div className={styles.wrapper}>
      <ActionableNotification
        className={styles.notice}
        kind="warning"
        role="status"
        inline
        lowContrast
        closeOnEscape={false}
        hideCloseButton
        title={write ? t("actingTitle", { name }) : t("viewingTitle", { name })}
        subtitle={t.rich(write ? "actingBody" : "viewingBody", {
          time: () => <LocalTime value={expiresAt} />,
        })}
        actionButtonLabel={t("back")}
        onActionButtonClick={goBack}
      />
    </div>
  );
}
