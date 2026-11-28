import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { AccountActivity } from "@/features/audit/components/account-activity";
import { parseAuditQuery } from "@/features/audit/lib/audit-query";
import { PageHeader } from "@/shared/ui/page-header";
import { TableSkeleton } from "@/shared/ui/skeleton";

/** A Atividade da conta: o registro dela, com o período no endereço. */
export default async function AccountActivityPage({
  searchParams,
}: PageProps<"/[locale]/account/activity">) {
  const t = await getTranslations("Audit");
  return (
    <>
      <PageHeader title={t("activityTitle")} meta={t("retention")} />
      <Suspense fallback={<TableSkeleton columns={4} rows={10} />}>
        {searchParams.then((search) => (
          <AccountActivity query={parseAuditQuery("account", search)} />
        ))}
      </Suspense>
    </>
  );
}
