"use client";

import { useTranslations } from "next-intl";

import { openFeedback } from "@/features/feedback/lib/open-feedback";
import { forgetPush } from "@/features/push/lib/forget-push";
import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { UserPanel } from "@/shared/ui/user-panel";
import styles from "./user-menu-panel.module.scss";

type Props = {
  label: string;
  name: string;
  avatarSrc?: string | null;
  /** Superadmin: "Administração" entre Conta e Sair. */
  admin?: boolean;
};

/**
 * O painel de quem está logado: Conta, Administração (só para o superadmin),
 * "Enviar feedback" (só abaixo do `md`, onde ele sai da barra)
 * e Sair. Sair desliga antes os avisos deste navegador (`forgetPush`) e volta
 * para o início: quase toda página é só para membros e, sem sessão, só
 * mostraria "entre para ver".
 */
export function UserMenuPanel({ label, name, avatarSrc, admin }: Props) {
  const t = useTranslations("Auth");
  const tFeedback = useTranslations("Feedback");
  const router = useRouter();
  const { run, pending } = useApiAction();

  return (
    <UserPanel
      label={label}
      name={name}
      avatarSrc={avatarSrc}
      items={[
        { label: t("account"), href: "/account" },
        ...(admin ? [{ label: t("admin"), href: "/admin" as const }] : []),
        {
          label: tFeedback("action"),
          onSelect: openFeedback,
          className: styles.phoneOnly,
        },
        {
          label: t("logout"),
          pending,
          onSelect: () =>
            run(
              async () => {
                await forgetPush();
                return api.POST("/auth/logout");
              },
              () => {
                router.replace("/");
                router.refresh();
              },
            ),
        },
      ]}
    />
  );
}
