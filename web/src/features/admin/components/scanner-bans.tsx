import { getLocale } from "next-intl/server";

import { SearchTransition } from "@/features/members/components/search-transition";
import { redirect } from "@/i18n/navigation";
import { apiErrorMessage } from "@/shared/api/errors";
import { Notice } from "@/shared/ui/notice";
import { type ListQuery, listHref } from "../lib/admin-query";
import { getScannerBans } from "../server";
import { ScannerBanTable } from "./scanner-ban-table";

/**
 * Os IPs banidos como scanner agora, 25 por página (da API), com "Tirar
 * banimento". Fica em `<Suspense>`.
 */
export async function ScannerBans({ query }: { query: ListQuery }) {
  const loaded = await getScannerBans(query.page);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const page = loaded.data;
  if (page.items.length === 0 && page.total > 0) {
    redirect({
      href: listHref("/admin/scanners", {
        page: Math.ceil(page.total / page.page_size),
      }),
      locale: await getLocale(),
    });
  }
  return (
    <SearchTransition>
      <ScannerBanTable page={page} />
    </SearchTransition>
  );
}
