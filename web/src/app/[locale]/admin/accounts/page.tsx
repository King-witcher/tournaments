import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { AccountList } from "@/features/admin/components/account-list";
import { CreateAccountButton } from "@/features/admin/components/create-account-button";
import { parseListQuery } from "@/features/admin/lib/admin-query";
import { PageHeader } from "@/shared/ui/page-header";
import { TableSkeleton } from "@/shared/ui/skeleton";

/** As contas do site, com a busca e as páginas no endereço. */
export default async function AdminAccountsPage({
  searchParams,
}: PageProps<"/[locale]/admin/accounts">) {
  const t = await getTranslations("Admin");
  return (
    <>
      <PageHeader
        inSideNav
        title={t("sections.accounts")}
        actions={<CreateAccountButton />}
      />
      <Suspense fallback={<TableSkeleton columns={6} rows={10} />}>
        {searchParams.then((search) => (
          <AccountList query={parseListQuery(search)} />
        ))}
      </Suspense>
    </>
  );
}
