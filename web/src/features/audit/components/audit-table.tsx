"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";
import { DataTable, type DataTableColumn } from "@/shared/ui/data-table";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { useAuditCells } from "../hooks/use-audit-cells";
import { type AuditEvent, useAuditText } from "../hooks/use-audit-text";
import { mergeNames, namesOf } from "../lib/audit-names";
import { type AuditQuery, isFiltered } from "../lib/audit-query";
import { type AuditSource, fetchAuditPage } from "../lib/fetch-page";
import { AuditDetail } from "./audit-detail";
import styles from "./audit-table.module.scss";

type Props = {
  source: AuditSource;
  /** O endereço da página, para os links que filtram (administração). */
  base: string;
  query: AuditQuery;
  /** A primeira página, buscada no servidor. */
  initial: components["schemas"]["AuditPage"];
  /** O nome de cada mapa pelo slug, para as partidas lançadas e corrigidas. */
  maps?: Record<string, string>;
};

/**
 * O registro numa tabela, do mais novo: quando, quem, a ação e o alvo (na
 * comunidade, também o torneio; no torneio, só isso; na administração, a
 * comunidade e o torneio;
 * na conta, o aparelho e o IP no lugar de quem e do alvo). O que mudou abre
 * embaixo da linha. "Carregar mais" traz a página seguinte (o cursor da
 * API) e a junta embaixo; os filtros trocam o endereço, e a tabela recomeça
 * (quem monta dá a `key` do endereço).
 */
export function AuditTable({ source, base, query, initial, maps }: Props) {
  const t = useTranslations("Audit");
  const [names, setNames] = useState(() => namesOf(initial));
  const text = useAuditText(maps, names);
  const cells = useAuditCells(source, base, query, names);
  const [items, setItems] = useState<AuditEvent[]>(initial.items);
  const [cursor, setCursor] = useState(initial.next_cursor ?? null);
  const { run, pending, error } = useApiAction();
  const account = source.scope === "account";

  const loadMore = () => {
    if (!cursor) return;
    run(
      () => fetchAuditPage(api, source, query, cursor),
      (page) => {
        setItems((current) => [...current, ...page.items]);
        setCursor(page.next_cursor ?? null);
        setNames((current) => mergeNames(current, namesOf(page)));
      },
    );
  };

  const columns: DataTableColumn[] = account
    ? [
        { key: "when", header: t("columns.when") },
        { key: "action", header: t("columns.action") },
        { key: "device", header: t("columns.device"), secondary: true },
        { key: "ip", header: t("columns.ip"), secondary: true },
      ]
    : [
        { key: "when", header: t("columns.when") },
        { key: "actor", header: t("columns.actor") },
        { key: "action", header: t("columns.action") },
        { key: "target", header: t("columns.target"), secondary: true },
        ...(source.scope === "admin"
          ? [{ key: "tenant", header: t("columns.tenant"), secondary: true }]
          : []),
        // No torneio, todos são dele.
        ...(source.scope === "tournament"
          ? []
          : [
              {
                key: "tournament",
                header: t("columns.tournament"),
                secondary: true,
              },
            ]),
      ];

  const detailLines = (event: AuditEvent) => {
    // A partida da série primeiro, depois o que mudou nela e o resto.
    const details = text.details(event);
    const lines = [
      ...details.filter((line) => line.key === "game"),
      ...text.changes(event),
      ...details.filter((line) => line.key !== "game"),
    ];
    // Na administração, o aparelho e o IP dos eventos de conta (na conta,
    // eles têm coluna).
    if (!account && event.action.startsWith("account.")) {
      if (event.ip) {
        lines.push({ key: "ip", text: t("details.ip", { value: event.ip }) });
      }
      if (event.user_agent) {
        lines.push({
          key: "device",
          text: t("details.device", { value: text.device(event.user_agent) }),
        });
      }
    }
    return lines;
  };

  return (
    <div className={styles.table}>
      <DataTable
        label={t(account ? "activityLabel" : "label")}
        searchable={false}
        paginated={false}
        columns={columns}
        rows={items.map((event) => {
          const lines = detailLines(event);
          return {
            id: String(event.id),
            cells: {
              when: <LocalDateTime value={event.created_at} />,
              actor: cells.actor(event),
              action: account ? (
                <>
                  {text.action(event)}
                  {/* No celular, sem as colunas do aparelho e do IP, embaixo da ação. */}
                  {(event.user_agent || event.ip) && (
                    <span className={styles.phoneOnly}>
                      {t("deviceAndIp", {
                        device: text.device(event.user_agent),
                        ip: event.ip ?? t("values.empty"),
                      })}
                    </span>
                  )}
                </>
              ) : (
                text.action(event)
              ),
              target: cells.target(event),
              tenant: cells.tenant(event),
              tournament: cells.tournament(event),
              device: event.user_agent ? text.device(event.user_agent) : null,
              ip: event.ip,
            },
            expanded:
              lines.length > 0 ? <AuditDetail lines={lines} /> : undefined,
          };
        })}
        empty={{ text: t(isFiltered(query) ? "emptyFiltered" : "empty") }}
      />
      {cursor && (
        <ActionWithNote error={error}>
          <Button kind="ghost" pending={pending} onClick={loadMore}>
            {t("loadMore")}
          </Button>
        </ActionWithNote>
      )}
    </div>
  );
}
