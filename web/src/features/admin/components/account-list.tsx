import { getTranslations } from "next-intl/server";

import { apiErrorMessage } from "@/shared/api/errors";
import { Notice } from "@/shared/ui/notice";
import type { ListQuery } from "../lib/admin-query";
import { getAdminAccounts } from "../server";
import { AccountTable } from "./account-table";
import { AdminList } from "./admin-list";

/** As contas do site, com busca por nome, email ou id. Fica em `<Suspense>`. */
export async function AccountList({ query }: { query: ListQuery }) {
  const [loaded, t] = await Promise.all([
    getAdminAccounts(query),
    getTranslations("Admin.accounts"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const page = loaded.data;
  return (
    <AdminList
      base="/admin/accounts"
      query={query}
      searchLabel={t("search")}
      page={{ ...page, empty: page.items.length === 0 }}
      columns={6}
    >
      <AccountTable page={page} query={query} />
    </AdminList>
  );
}
