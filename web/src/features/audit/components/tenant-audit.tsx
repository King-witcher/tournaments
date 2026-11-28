import { notFound } from "next/navigation";
import { getLocale } from "next-intl/server";

import { getMembers } from "@/features/members/server";
import { getTenant } from "@/features/tenants/server";
import { localizedName } from "@/features/tournaments/lib/localize";
import { serverApi } from "@/shared/api/server";
import { auditPeople } from "../lib/audit-people";
import type { AuditQuery } from "../lib/audit-query";
import { getAuditPage } from "../server";
import type { FilterItem } from "./audit-filters";
import { AuditLog } from "./audit-log";

/**
 * A Auditoria da comunidade, só da organização (o jogador não tem o item no
 * menu, e para ele a página não existe): o registro com os membros e os
 * torneios para filtrar. Sem acesso, o cabeçalho já mostra o erro. Fica em
 * `<Suspense>`.
 */
export async function TenantAudit({
  slug,
  query,
}: {
  slug: string;
  query: AuditQuery;
}) {
  const loaded = await getTenant(slug);
  if (loaded.kind !== "ok") return null;
  if (loaded.tenant.role === "player") notFound();
  const api = await serverApi();
  const [page, members, tournaments, locale] = await Promise.all([
    getAuditPage({ scope: "tenant", tenant: slug }, query),
    getMembers(slug),
    api
      .GET("/tenants/{slug}/tournaments", { params: { path: { slug } } })
      .then(({ data }) => data ?? [])
      .catch(() => []),
    getLocale(),
  ]);
  const tournamentItems: FilterItem[] = tournaments.map((tr) => ({
    id: tr.slug,
    label: localizedName(tr, locale),
  }));

  return (
    <AuditLog
      source={{ scope: "tenant", tenant: slug }}
      base={`/${slug}/audit`}
      query={query}
      loaded={page}
      people={auditPeople(members, page, query.person, locale)}
      tournaments={tournamentItems}
    />
  );
}
