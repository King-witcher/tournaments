"use client";

import { useTranslations } from "next-intl";
import { type ReactNode, useState } from "react";

import type { components } from "@/shared/api/schema";
import { Stack } from "@/shared/ui/carbon/stack";
import { ContentSwitcher } from "@/shared/ui/content-switcher";
import { DataTable, type DataTableRow } from "@/shared/ui/data-table";
import styles from "./ticket-table.module.scss";

type Status = components["schemas"]["TicketStatus"];
type Filter = Status | "all";

export type TicketRow = DataTableRow & { status: Status };

type Props = {
  /** A organização: todas as colunas, a busca e o filtro de estado. */
  organizer: boolean;
  /** Na ordem da API: abertos primeiro. */
  rows: TicketRow[];
  /** "Abrir chamado", na barra. */
  action: ReactNode;
};

/**
 * A tabela dos chamados. Para a organização, o número e o título, quem abriu,
 * o estado, quem assumiu e a última atividade, com busca e o filtro de
 * estado (Todos, Abertos, Fechados) em cima da tabela, como as vistas do
 * mesmo conteúdo; para quem joga, que tem poucos,
 * só o título, o estado e a última atividade. A linha abre o chamado.
 */
export function TicketTable({ organizer, rows, action }: Props) {
  const t = useTranslations("Tickets");
  const [filter, setFilter] = useState<Filter>("all");
  // O estado filtra depois da busca, dentro da tabela: a busca fica à vista e
  // vale também quando o filtro esvazia a lista.
  const status = new Map(rows.map((row) => [row.id, row.status]));

  return (
    <Stack gap={5}>
      {organizer && rows.length > 0 && (
        <div className={styles.filter}>
          <ContentSwitcher
            aria-label={t("filter.label")}
            value={filter}
            onChange={setFilter}
            options={[
              { value: "all", text: t("filter.all") },
              { value: "open", text: t("filter.open") },
              { value: "closed", text: t("filter.closed") },
            ]}
          />
        </div>
      )}
      <DataTable
        label={t("title")}
        primaryColumn="title"
        searchable={organizer}
        columns={[
          { key: "title", header: t("columns.title") },
          ...(organizer
            ? [{ key: "author", header: t("columns.author"), secondary: true }]
            : []),
          { key: "status", header: t("columns.status") },
          ...(organizer
            ? [
                {
                  key: "assignee",
                  header: t("columns.assignee"),
                  secondary: true,
                },
              ]
            : []),
          { key: "activity", header: t("columns.activity"), secondary: true },
        ]}
        rows={rows}
        filter={
          filter === "all" ? undefined : (row) => status.get(row.id) === filter
        }
        filterEmpty={filter === "open" ? t("emptyOpen") : t("emptyClosed")}
        toolbar={action}
        empty={{ text: t("empty") }}
      />
    </Stack>
  );
}
