import { useTranslations } from "next-intl";

import { shownNickname } from "@/features/members/lib/nickname";
import type { components } from "@/shared/api/schema";
import { ButtonLink } from "@/shared/ui/button-link";
import { TaskNotice } from "@/shared/ui/task-notice";
import type { Severity } from "../lib/severity";
import { KeepShorthandedButton } from "./keep-shorthanded-button";
import styles from "./shorthanded-notice.module.scss";

/**
 * Um time da chave desfalcado: embaixo do título, o time, quantos faltam e
 * os reservas que podem entrar. Duas saídas, lado a lado como os botões
 * `ghost` do `Callout`: "Abrir times" (a seção onde se substitui) e
 * "Manter desfalcado", que o tira das pendências. O `Callout` do Carbon não
 * aceita link solto no texto (todo controle dentro dele precisa do
 * `aria-describedby` do título, que só os botões recebem).
 */
export function ShorthandedNotice({
  kind,
  item,
}: {
  kind: Severity;
  item: components["schemas"]["ShorthandedTeam"];
}) {
  const t = useTranslations("Organizing.shorthanded");
  const tTeam = useTranslations("Team");
  const tMember = useTranslations("Member");
  const { tournament } = item;
  const team =
    item.name ??
    tTeam("teamOf", {
      captain: shownNickname(item.captain, tMember("deletedAccount")),
    });

  return (
    <TaskNotice
      kind={kind}
      title={t("title")}
      meta={`${team} · ${t("missing", { count: item.team_size - item.active })} · ${t("reserves", { count: item.reserves })}`}
      action={
        <div className={styles.actions}>
          <ButtonLink
            href={`/${tournament.tenant_slug}/${tournament.slug}/teams`}
            kind="ghost"
            size="sm"
          >
            {t("open")}
          </ButtonLink>
          <KeepShorthandedButton
            tenant={tournament.tenant_slug}
            tournament={tournament.slug}
            team={item.team}
          />
        </div>
      }
    />
  );
}
