import { getLocale, getTranslations } from "next-intl/server";
import type { ReactNode } from "react";

import { PendingContent } from "@/features/members/components/pending-content";
import { SearchTransition } from "@/features/members/components/search-transition";
import { redirect } from "@/i18n/navigation";
import { Stack } from "@/shared/ui/carbon/stack";
import { TableSkeleton } from "@/shared/ui/skeleton";
import { type ListQuery, listHref } from "../lib/admin-query";
import { AdminSearch } from "./admin-search";

type Props = {
  /** A lista (`/admin/tenants`). */
  base: string;
  query: ListQuery;
  /** O rótulo da busca. */
  searchLabel: string;
  /** O que a API devolveu: a página e o total, para a página além do fim. */
  page: { total: number; page_size: number; empty: boolean };
  columns: number;
  /** A tabela. */
  children: ReactNode;
};

/**
 * Uma lista da administração com busca e páginas no endereço (comunidades,
 * contas): a busca em cima e a tabela, que fica em esqueleto enquanto a
 * página nova chega. A página além do fim vai para a última.
 */
export async function AdminList({
  base,
  query,
  searchLabel,
  page,
  columns,
  children,
}: Props) {
  const t = await getTranslations("Admin");
  if (page.empty && page.total > 0) {
    redirect({
      href: listHref(base, {
        ...query,
        page: Math.ceil(page.total / page.page_size),
      }),
      locale: await getLocale(),
    });
  }
  return (
    <SearchTransition>
      <Stack gap={6}>
        <AdminSearch base={base} query={query.q} label={searchLabel} />
        <PendingContent
          label={t("loading")}
          fallback={<TableSkeleton columns={columns} rows={10} />}
        >
          {children}
        </PendingContent>
      </Stack>
    </SearchTransition>
  );
}
