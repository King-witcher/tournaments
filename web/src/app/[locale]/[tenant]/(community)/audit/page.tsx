import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { TenantAudit } from "@/features/audit/components/tenant-audit";
import { parseAuditQuery } from "@/features/audit/lib/audit-query";
import { TenantHeader } from "@/features/tenants/components/tenant-header";
import { PageHeaderSkeleton, TableSkeleton } from "@/shared/ui/skeleton";

/**
 * A Auditoria da comunidade, para a organização: o registro dela e dos
 * torneios, com os filtros no endereço.
 */
export default async function TenantAuditPage({
  params,
  searchParams,
}: PageProps<"/[locale]/[tenant]/audit">) {
  const t = await getTranslations("Audit");
  return (
    <>
      <Suspense
        fallback={
          <PageHeaderSkeleton breadcrumb="belowLg" meta label={t("loading")} />
        }
      >
        {params.then(({ tenant }) => (
          <TenantHeader
            slug={tenant}
            title={t("title")}
            meta={t("retention")}
          />
        ))}
      </Suspense>
      <Suspense fallback={<TableSkeleton columns={6} rows={10} />}>
        {Promise.all([params, searchParams]).then(([{ tenant }, search]) => (
          <TenantAudit
            slug={tenant}
            query={parseAuditQuery("tenant", search)}
          />
        ))}
      </Suspense>
    </>
  );
}
