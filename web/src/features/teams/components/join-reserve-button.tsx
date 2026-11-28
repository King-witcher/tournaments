"use client";

import { useTranslations } from "next-intl";

import { MY_PARTICIPATION_ID } from "@/features/participants/lib/focus";
import { TOURNAMENT_TITLE_ID } from "@/features/tournaments/lib/focus";
import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { focusIfLost } from "@/shared/lib/focus";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button, type ButtonKind } from "@/shared/ui/button";

type Props = {
  tenant: string;
  slug: string;
  /** `primary` para quem joga; `tertiary` para a organização. */
  kind?: ButtonKind;
};

/**
 * "Entrar como reserva", no lugar da inscrição, com o TDM em andamento: quem
 * vê, fora dos times (também quem saiu do torneio), entra sem time. Sair da
 * reserva fica no ⋯ do cabeçalho, com confirmação. Feito, o botão some e o
 * foco vai para "Sua situação".
 */
export function JoinReserveButton({ tenant, slug, kind = "primary" }: Props) {
  const t = useTranslations("Participants.reserve");
  const router = useRouter();
  const { run, pending, error } = useApiAction();

  return (
    <ActionWithNote error={error}>
      <Button
        kind={kind}
        pending={pending}
        onClick={() =>
          run(
            () =>
              api.POST("/tenants/{slug}/tournaments/{tournament}/reserve", {
                params: { path: { slug: tenant, tournament: slug } },
              }),
            () => {
              router.refresh();
              focusIfLost(MY_PARTICIPATION_ID);
              focusIfLost(TOURNAMENT_TITLE_ID);
            },
          )
        }
      >
        {t("join")}
      </Button>
    </ActionWithNote>
  );
}
