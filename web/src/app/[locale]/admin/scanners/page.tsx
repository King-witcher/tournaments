import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { ScannerBans } from "@/features/admin/components/scanner-bans";
import { parseListQuery } from "@/features/admin/lib/admin-query";
import { PageHeader } from "@/shared/ui/page-header";
import { TableSkeleton } from "@/shared/ui/skeleton";

/** Os IPs banidos como scanner, com "Tirar banimento" e as páginas no endereço. */
export default async function AdminScannersPage({
  searchParams,
}: PageProps<"/[locale]/admin/scanners">) {
  const t = await getTranslations("Admin");
  return (
    <>
      <PageHeader inSideNav title={t("sections.scanners")} />
      <Suspense fallback={<TableSkeleton columns={2} rows={5} />}>
        {searchParams.then((search) => (
          <ScannerBans query={parseListQuery(search)} />
        ))}
      </Suspense>
    </>
  );
}
