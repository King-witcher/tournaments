"use client";

import { useTranslations } from "next-intl";
import { useRef, useState } from "react";

import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import {
  type OverflowAction,
  OverflowActions,
} from "@/shared/ui/overflow-actions";
import { Toast } from "@/shared/ui/toast";
import { AccountEmailModal } from "./account-email-modal";

type Props = {
  userId: number;
  name: string;
  /** O email de agora: o item vira "Trocar email". */
  email?: string | null;
  /** Outro superadmin (ou quem vê): sem "Ver como" e "Entrar como". */
  isSuperadmin: boolean;
};

/**
 * O ⋯ da linha da conta: pôr ou trocar o email (o `AccountEmailModal`), "Ver
 * como" (só ver) e "Entrar como" (agir como a conta, com a confirmação). Ao
 * entrar na conta, a página inteira recarrega no início dela: a conexão do
 * tempo real e o que o navegador guardou eram da conta de quem pediu.
 */
export function AccountActions({ userId, name, email, isSuperadmin }: Props) {
  const t = useTranslations("Admin.accounts");
  const menu = useRef<HTMLSpanElement>(null);
  const trigger = useRef<HTMLElement | null>(null);
  const [editing, setEditing] = useState(false);
  const [sentTo, setSentTo] = useState<string>();
  const { run, pending, error } = useApiAction();

  const impersonate = (write: boolean) =>
    run(
      () =>
        api.POST("/admin/accounts/{user_id}/impersonation", {
          params: { path: { user_id: userId } },
          body: { write },
        }),
      () => window.location.assign("/"),
    );

  const items: OverflowAction[] = [
    {
      label: email ? t("email.change") : t("email.add"),
      onSelect: () => {
        trigger.current = menu.current?.querySelector("button") ?? null;
        setSentTo(undefined);
        setEditing(true);
      },
    },
  ];
  if (!isSuperadmin) {
    items.push(
      { label: t("impersonation.view"), onSelect: () => impersonate(false) },
      {
        label: t("impersonation.act"),
        onSelect: () => impersonate(true),
        confirm: {
          title: t("impersonation.actTitle", { name }),
          question: t("impersonation.actQuestion", { name }),
        },
      },
    );
  }

  return (
    <>
      <ActionWithNote error={error} align="end">
        <span ref={menu}>
          <OverflowActions items={items} pending={pending} size="sm" />
        </span>
      </ActionWithNote>
      {editing && (
        <AccountEmailModal
          userId={userId}
          name={name}
          email={email}
          returnFocusTo={trigger}
          onClose={() => setEditing(false)}
          onSent={(to) => {
            setEditing(false);
            setSentTo(to);
            trigger.current?.focus();
          }}
        />
      )}
      <Toast
        open={sentTo !== undefined}
        onClose={() => setSentTo(undefined)}
        title={t("email.sent", { email: sentTo ?? "" })}
      />
    </>
  );
}
