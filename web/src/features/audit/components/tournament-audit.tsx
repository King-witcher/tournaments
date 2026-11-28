import { getLocale, getTranslations } from "next-intl/server";

import { getMembers } from "@/features/members/server";
import { loadTournament } from "@/features/tournaments/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { PageError } from "@/shared/ui/page-error";
import { auditPeople } from "../lib/audit-people";
import type { AuditQuery } from "../lib/audit-query";
import { getAuditPage } from "../server";
import { AuditLog } from "./audit-log";

/**
 * A seção Auditoria do torneio, só da organização (o jogador não tem a
 * seção no menu, e a API recusa): o registro da comunidade com o escopo do
 * torneio, pela rota dele, com os membros para filtrar. Sem o torneio, o
 * layout já mostra o erro. Fica em `<Suspense>`.
 */
export async function TournamentAudit({
  tenant,
  slug,
  query,
}: {
  tenant: string;
  slug: string;
  query: AuditQuery;
}) {
  const loaded = await loadTournament(tenant, slug);
  if (loaded.kind !== "ok") return null;
  if (loaded.me.role === "player") {
    const tNav = await getTranslations("Nav");
    return (
      <PageError href={`/${tenant}/${slug}`} label={tNav("backToTournament")}>
        {await apiErrorMessage("tenant.forbidden")}
      </PageError>
    );
  }
  const source = { scope: "tournament", tenant, tournament: slug } as const;
  const [page, members, locale] = await Promise.all([
    getAuditPage(source, query),
    getMembers(tenant),
    getLocale(),
  ]);

  return (
    <AuditLog
      source={source}
      base={`/${tenant}/${slug}/audit`}
      query={query}
      loaded={page}
      people={auditPeople(members, page, query.person, locale)}
    />
  );
}
