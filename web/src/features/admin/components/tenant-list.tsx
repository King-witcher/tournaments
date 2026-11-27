import { getTranslations } from "next-intl/server";

import { apiErrorMessage } from "@/shared/api/errors";
import { Notice } from "@/shared/ui/notice";
import type { ListQuery } from "../lib/admin-query";
import { getAdminTenants } from "../server";
import { AdminList } from "./admin-list";
import { TenantTable } from "./tenant-table";

/** As comunidades do site, com busca por nome ou endereço. Fica em `<Suspense>`. */
export async function TenantList({ query }: { query: ListQuery }) {
  const [loaded, t] = await Promise.all([
    getAdminTenants(query),
    getTranslations("Admin.tenants"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const page = loaded.data;
  return (
    <AdminList
      base="/admin/tenants"
      query={query}
      searchLabel={t("search")}
      page={{ ...page, empty: page.items.length === 0 }}
      columns={7}
    >
      <TenantTable page={page} query={query} />
    </AdminList>
  );
}
