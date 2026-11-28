"use client";

import { useTranslations } from "next-intl";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import type { components } from "@/shared/api/schema";
import { DataTable } from "@/shared/ui/data-table";
import { LocalDate } from "@/shared/ui/local-date";
import { StatusTag } from "@/shared/ui/status-tag";
import { type ListQuery, listHref } from "../lib/admin-query";
import { AccountActions } from "./account-actions";
import styles from "./account-table.module.scss";

type Props = {
  page: components["schemas"]["AdminAccountPage"];
  query: ListQuery;
};

const LOGINS = ["discord", "google", "password"] as const;

/**
 * As contas, da mais nova: nome (com a etiqueta do superadmin), id, os
 * logins, o email, as comunidades em que é membro e a criação. Na linha, o ⋯
 * com o email e o "Ver como" e "Entrar como" (menos na conta excluída).
 */
export function AccountTable({ page, query }: Props) {
  const t = useTranslations("Admin");
  const { navigate } = useSearchTransition();
  return (
    <DataTable
      label={t("accounts.label")}
      columns={[
        { key: "name", header: t("accounts.columns.name") },
        { key: "id", header: t("accounts.columns.id"), secondary: true },
        {
          key: "logins",
          header: t("accounts.columns.logins"),
          secondary: true,
        },
        { key: "email", header: t("accounts.columns.email"), secondary: true },
        { key: "tenants", header: t("accounts.columns.tenants") },
        {
          key: "created",
          header: t("accounts.columns.created"),
          secondary: true,
        },
      ]}
      rows={page.items.map((account) => {
        const logins = LOGINS.filter((login) => account[login]).map((login) =>
          t(`accounts.logins.${login}`),
        );
        return {
          id: String(account.user_id),
          cells: {
            name: (
              <span className={styles.name}>
                {account.deleted ? t("deletedAccount") : account.display_name}
                {account.is_superadmin && (
                  <StatusTag status="neutral" size="sm">
                    {t("accounts.superadmin")}
                  </StatusTag>
                )}
              </span>
            ),
            id: account.user_id,
            logins: logins.length > 0 ? logins.join(", ") : t("accounts.none"),
            email: account.email ?? "",
            tenants: account.tenants.map((tenant) => tenant.name).join(", "),
            created: <LocalDate value={account.created_at} />,
          },
          actions: account.deleted ? undefined : (
            <AccountActions
              userId={account.user_id}
              name={account.display_name}
              email={account.email}
              isSuperadmin={account.is_superadmin}
            />
          ),
        };
      })}
      paging={{
        page: page.page,
        pageSize: page.page_size,
        totalItems: page.total,
        onPageChange: (next) =>
          navigate(listHref("/admin/accounts", { ...query, page: next })),
      }}
      empty={{
        text: query.q ? t("accounts.emptySearch") : t("accounts.empty"),
      }}
    />
  );
}
