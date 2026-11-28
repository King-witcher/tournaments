import { notFound } from "next/navigation";
import { getLocale } from "next-intl/server";

import { getMembers } from "@/features/members/server";
import { getTenant } from "@/features/tenants/server";
import { localizedName } from "@/features/tournaments/lib/localize";
import { serverApi } from "@/shared/api/server";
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
  const people: FilterItem[] = members
    .map((m) => ({ id: String(m.user_id), label: m.nickname }))
    .toSorted((a, b) => a.label.localeCompare(b.label, locale));
  // A pessoa filtrada que já saiu da comunidade: o nome dela nos eventos.
  const person = query.person;
  if (person !== undefined && !people.some((p) => p.id === String(person))) {
    const items = page.ok ? page.data.items : [];
    const name =
      items.find((e) => e.actor?.user_id === person)?.actor?.name ??
      items.find((e) => e.target?.type === "user" && e.target.id === person)
        ?.target?.name;
    if (name) people.push({ id: String(person), label: name });
  }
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
      people={people}
      tournaments={tournamentItems}
    />
  );
}
