"use client";

import { useTranslations } from "next-intl";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";

type Props = { tenant: string; tournament: string; team: number };

/**
 * "Manter desfalcado", no aviso do time desfalcado: o time joga assim e sai
 * das pendências (volta se perder mais alguém). Não pede confirmação: não
 * muda o time, e o aviso volta sozinho no próximo desfalque.
 */
export function KeepShorthandedButton({ tenant, tournament, team }: Props) {
  const t = useTranslations("Organizing.shorthanded");
  const router = useRouter();
  const { run, pending, error } = useApiAction();

  return (
    <ActionWithNote error={error}>
      <Button
        kind="ghost"
        size="sm"
        pending={pending}
        onClick={() =>
          run(
            () =>
              api.POST(
                "/tenants/{slug}/tournaments/{tournament}/teams/{team}/shorthanded",
                { params: { path: { slug: tenant, tournament, team } } },
              ),
            () => router.refresh(),
          )
        }
      >
        {t("keep")}
      </Button>
    </ActionWithNote>
  );
}
