"use client";

import { useTranslations } from "next-intl";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import type { components } from "@/shared/api/schema";
import { DataTable } from "@/shared/ui/data-table";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { listHref } from "../lib/admin-query";
import { UnbanButton } from "./unban-button";

type Props = { page: components["schemas"]["ScannerBanPage"] };

/**
 * Os banimentos, do mais recente: o IP (ou o bloco do IPv6), até quando e,
 * na linha, "Tirar banimento". A API pagina (podem ser milhares).
 */
export function ScannerBanTable({ page }: Props) {
  const t = useTranslations("Admin.scanners");
  const { navigate } = useSearchTransition();
  return (
    <DataTable
      label={t("label")}
      columns={[
        { key: "ip", header: t("columns.ip") },
        { key: "until", header: t("columns.until"), secondary: true },
      ]}
      rows={page.items.map((ban) => ({
        id: ban.ip,
        cells: {
          ip: ban.ip,
          until: <LocalDateTime value={ban.until} />,
        },
        actions: <UnbanButton ip={ban.ip} />,
      }))}
      paging={{
        page: page.page,
        pageSize: page.page_size,
        totalItems: page.total,
        onPageChange: (next) =>
          navigate(listHref("/admin/scanners", { page: next })),
      }}
      empty={{ text: t("empty") }}
    />
  );
}
