import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { TournamentAudit } from "@/features/audit/components/tournament-audit";
import { parseAuditQuery } from "@/features/audit/lib/audit-query";
import { TabLoading, TableSkeleton } from "@/shared/ui/skeleton";

/**
 * A seção Auditoria do torneio, para a organização: o registro dele, com os
 * filtros no endereço.
 */
export default async function TournamentAuditPage({
  params,
  searchParams,
}: PageProps<"/[locale]/[tenant]/[tournament]/audit">) {
  const t = await getTranslations("Audit");
  return (
    <Suspense
      fallback={
        <TabLoading label={t("loading")}>
          <TableSkeleton columns={5} rows={10} />
        </TabLoading>
      }
    >
      {Promise.all([params, searchParams]).then(
        ([{ tenant, tournament }, search]) => (
          <TournamentAudit
            tenant={tenant}
            slug={tournament}
            query={parseAuditQuery("tournament", search)}
          />
        ),
      )}
    </Suspense>
  );
}
