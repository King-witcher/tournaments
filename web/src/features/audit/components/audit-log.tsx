import { notFound } from "next/navigation";
import { getTranslations } from "next-intl/server";

import { loadMaps } from "@/features/matches/server";
import { PendingContent } from "@/features/members/components/pending-content";
import { SearchTransition } from "@/features/members/components/search-transition";
import { apiErrorMessage } from "@/shared/api/errors";
import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { Notice } from "@/shared/ui/notice";
import { TableSkeleton } from "@/shared/ui/skeleton";
import { type AuditQuery, auditHref } from "../lib/audit-query";
import type { AuditSource } from "../lib/fetch-page";
import type { LoadedAudit } from "../server";
import { AuditFilters, type FilterItem, type FilterTag } from "./audit-filters";
import { AuditTable } from "./audit-table";

type Props = {
  source: AuditSource;
  /** O endereço da página (`/admin/audit`). */
  base: string;
  query: AuditQuery;
  /** A primeira página, buscada por quem monta (junto das listas dos filtros). */
  loaded: LoadedAudit;
  people?: FilterItem[];
  tournaments?: FilterItem[];
};

/**
 * O registro de um lugar: os filtros e a tabela da primeira página, que fica em esqueleto
 * enquanto a página do filtro novo chega. 404 da API (a administração para
 * quem não é superadmin) vira o "não encontrado"; outro erro, a mensagem.
 */
export async function AuditLog({
  source,
  base,
  query,
  loaded,
  people,
  tournaments,
}: Props) {
  const [t, maps] = await Promise.all([
    getTranslations("Audit"),
    // Os nomes dos mapas das séries; a conta não tem série.
    source.scope === "account" ? [] : loadMaps(),
  ]);
  if (!loaded.ok) {
    if (loaded.status === 404) notFound();
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const page = loaded.data;
  const columns = { account: 4, tournament: 5, tenant: 6, admin: 6 }[
    source.scope
  ];

  return (
    <SearchTransition>
      <Stack gap={6}>
        <AuditFilters
          scope={source.scope}
          base={base}
          query={query}
          people={people}
          tournaments={tournaments}
          tags={source.scope === "admin" ? adminTags(query, page.items, t) : []}
        />
        <PendingContent
          label={t("loading")}
          fallback={<TableSkeleton columns={columns} rows={10} />}
        >
          <AuditTable
            key={auditHref(base, query)}
            source={source}
            base={base}
            query={query}
            initial={page}
            maps={Object.fromEntries(maps.map((m) => [m.slug, m.name]))}
          />
        </PendingContent>
      </Stack>
    </SearchTransition>
  );
}

type Translate = Awaited<ReturnType<typeof getTranslations<"Audit">>>;
type Event = components["schemas"]["AuditEvent"];

/**
 * Na administração, os filtros que só os links da tabela põem (a pessoa, a
 * comunidade e o torneio pelo id), com o nome lido dos eventos da página;
 * sem evento, o número.
 */
function adminTags(query: AuditQuery, items: Event[], t: Translate) {
  const tags: FilterTag[] = [];
  const unknown = (id: number) => t("filters.unknown", { id });
  if (query.person !== undefined) {
    const id = query.person;
    const name =
      items.find((e) => e.actor?.user_id === id)?.actor?.name ??
      items.find((e) => e.target?.type === "user" && e.target.id === id)?.target
        ?.name;
    tags.push({
      key: "person",
      label: t("filters.personTag", {
        name:
          name === undefined || name === null
            ? unknown(id)
            : name || t("deletedAccount"),
      }),
      clear: { person: undefined },
    });
  }
  if (query.tenantId !== undefined) {
    const id = query.tenantId;
    const label = items.find((e) => e.tenant?.id === id)?.tenant?.label;
    tags.push({
      key: "tenant",
      label: t("filters.tenantTag", { name: label ?? unknown(id) }),
      clear: { tenantId: undefined },
    });
  }
  if (query.tournamentId !== undefined) {
    const id = query.tournamentId;
    const label = items.find((e) => e.tournament?.id === id)?.tournament?.label;
    tags.push({
      key: "tournament",
      label: t("filters.tournamentTag", { name: label ?? unknown(id) }),
      clear: { tournamentId: undefined },
    });
  }
  return tags;
}
