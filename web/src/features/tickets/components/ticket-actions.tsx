"use client";

import { useTranslations } from "next-intl";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { focusIfLost } from "@/shared/lib/focus";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";
import { TICKET_TITLE_ID } from "../lib/focus";
import styles from "./ticket-actions.module.scss";

type Props = {
  tenant: string;
  tournament: string;
  number: number;
  can: components["schemas"]["TicketActions"];
};

type Action = "assign" | "release" | "close" | "reopen";

/**
 * As ações do chamado no cabeçalho, conforme quem vê: "Assumir" (primária,
 * para a organização, sem ninguém assumido), "Liberar" (quem assumiu),
 * "Fechar chamado" e "Reabrir chamado" (quem abriu e a organização). Depois
 * de cada uma a página recarrega e o foco vai ao título, porque o botão
 * troca. Quem assume depois de outra pessoa vê o nome dela no erro, embaixo
 * dos botões, e a página já mostra quem assumiu.
 */
export function TicketActions({ tenant, tournament, number, can }: Props) {
  const t = useTranslations("Tickets.actions");
  const router = useRouter();
  const { runAs, buttonFor, error } = useApiAction();
  const path = {
    params: { path: { slug: tenant, tournament, ticket: number } },
  };

  const act = (action: Action) =>
    runAs(
      action,
      () => {
        if (action === "assign")
          return api.POST(
            "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/assignment",
            path,
          );
        if (action === "release")
          return api.DELETE(
            "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/assignment",
            path,
          );
        if (action === "close")
          return api.POST(
            "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/close",
            path,
          );
        return api.POST(
          "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/reopen",
          path,
        );
      },
      () => {
        router.refresh();
        focusIfLost(TICKET_TITLE_ID);
      },
      // Outra pessoa assumiu ou fechou antes: a página mostra o que houve.
      () => router.refresh(),
    );

  const buttons: { action: Action; kind: "primary" | "secondary" }[] = [
    ...(can.assign
      ? [{ action: "assign" as const, kind: "primary" as const }]
      : []),
    ...(can.release
      ? [{ action: "release" as const, kind: "secondary" as const }]
      : []),
    ...(can.close
      ? [{ action: "close" as const, kind: "secondary" as const }]
      : []),
    ...(can.reopen
      ? [{ action: "reopen" as const, kind: "secondary" as const }]
      : []),
  ];

  return (
    <ActionWithNote error={error}>
      <div className={styles.buttons}>
        {buttons.map(({ action, kind }) => (
          <Button
            key={action}
            kind={kind}
            onClick={() => act(action)}
            {...buttonFor(action)}
          >
            {t(action)}
          </Button>
        ))}
      </div>
    </ActionWithNote>
  );
}
