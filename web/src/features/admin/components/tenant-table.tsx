"use client";

import { useTranslations } from "next-intl";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import type { components } from "@/shared/api/schema";
import { DataTable } from "@/shared/ui/data-table";
import { LocalDate } from "@/shared/ui/local-date";
import { type ListQuery, listHref } from "../lib/admin-query";

type Props = {
  page: components["schemas"]["AdminTenantPage"];
  query: ListQuery;
};

/**
 * As comunidades, da mais nova: nome, endereço (sem link: a página dela só
 * abre para os membros),
 * dono, membros ativos, torneios, criação e a exclusão agendada. Só leitura.
 */
export function TenantTable({ page, query }: Props) {
  const t = useTranslations("Admin");
  const { navigate } = useSearchTransition();
  return (
    <DataTable
      label={t("tenants.label")}
      columns={[
        { key: "name", header: t("tenants.columns.name") },
        { key: "slug", header: t("tenants.columns.slug"), secondary: true },
        { key: "owner", header: t("tenants.columns.owner"), secondary: true },
        { key: "members", header: t("tenants.columns.members") },
        {
          key: "tournaments",
          header: t("tenants.columns.tournaments"),
          secondary: true,
        },
        {
          key: "created",
          header: t("tenants.columns.created"),
          secondary: true,
        },
        {
          key: "deletion",
          header: t("tenants.columns.deletion"),
          secondary: true,
        },
      ]}
      rows={page.items.map((tenant) => ({
        id: tenant.slug,
        cells: {
          name: tenant.name,
          slug: tenant.slug,
          owner: tenant.owner
            ? tenant.owner.display_name || t("deletedAccount")
            : "",
          members: tenant.members,
          tournaments: tenant.tournaments,
          created: <LocalDate value={tenant.created_at} />,
          deletion: tenant.deletion_due_at ? (
            <LocalDate value={tenant.deletion_due_at} />
          ) : (
            ""
          ),
        },
      }))}
      paging={{
        page: page.page,
        pageSize: page.page_size,
        totalItems: page.total,
        onPageChange: (next) =>
          navigate(listHref("/admin/tenants", { ...query, page: next })),
      }}
      empty={{ text: query.q ? t("tenants.emptySearch") : t("tenants.empty") }}
    />
  );
}
