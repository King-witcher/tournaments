import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { TenantList } from "@/features/admin/components/tenant-list";
import { parseListQuery } from "@/features/admin/lib/admin-query";
import { PageHeader } from "@/shared/ui/page-header";
import { TableSkeleton } from "@/shared/ui/skeleton";

/** As comunidades do site, com a busca e as páginas no endereço. */
export default async function AdminTenantsPage({
  searchParams,
}: PageProps<"/[locale]/admin/tenants">) {
  const t = await getTranslations("Admin");
  return (
    <>
      <PageHeader inSideNav title={t("sections.tenants")} />
      <Suspense fallback={<TableSkeleton columns={7} rows={10} />}>
        {searchParams.then((search) => (
          <TenantList query={parseListQuery(search)} />
        ))}
      </Suspense>
    </>
  );
}
