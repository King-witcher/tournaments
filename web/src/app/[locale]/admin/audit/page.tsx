import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { AdminAudit } from "@/features/audit/components/admin-audit";
import { parseAuditQuery } from "@/features/audit/lib/audit-query";
import { PageHeader } from "@/shared/ui/page-header";
import { TableSkeleton } from "@/shared/ui/skeleton";

/** A Auditoria do site, com os filtros no endereço. */
export default async function AdminAuditPage({
  searchParams,
}: PageProps<"/[locale]/admin/audit">) {
  const t = await getTranslations("Audit");
  return (
    <>
      <PageHeader inSideNav title={t("title")} meta={t("retention")} />
      <Suspense fallback={<TableSkeleton columns={6} rows={10} />}>
        {searchParams.then((search) => (
          <AdminAudit query={parseAuditQuery("admin", search)} />
        ))}
      </Suspense>
    </>
  );
}
