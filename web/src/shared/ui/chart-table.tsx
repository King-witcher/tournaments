"use client";

import type { TreemapChartOptions as BaseChartOptions } from "@carbon/charts-react";
import { useTranslations } from "next-intl";
import { type RefObject, useMemo, useRef, useState } from "react";

import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "./carbon/data-table";
import { PassiveModal } from "./passive-modal";

/**
 * Os números do gráfico em linhas, com os rótulos que se leem (o nome do
 * mapa, "60%", "3 de 5"), já no idioma da página: a tabela de "Mostrar como
 * tabela" e o CSV de "Exportar".
 */
export type ChartTable = { headers: string[]; rows: string[][] };

/** O ícone "Data table" do Carbon, o mesmo que o Carbon Charts usa para a tabela. */
const TABLE_ICON =
  '<rect x="4" y="6" width="18" height="2"/><rect x="4" y="12" width="18" height="2"/><rect x="4" y="18" width="18" height="2"/><rect x="4" y="24" width="18" height="2"/><rect x="26" y="6" width="2" height="2"/><rect x="26" y="12" width="2" height="2"/><rect x="26" y="18" width="2" height="2"/><rect x="26" y="24" width="2" height="2"/>';

/** O id do botão da tabela na barra (o Carbon Charts põe o do gráfico na frente). */
const TABLE_CONTROL = "show-as-table";

/** Nome de arquivo sem o que o sistema recusa ("Mapas mais banidos.csv"). */
function fileName(label: string) {
  return label.replace(/[\\/:*?"<>|]+/g, " ").trim() || "chart";
}

/**
 * A barra de ferramentas do Carbon Charts, no canto de cima do gráfico:
 * "Mostrar como tabela" (o ícone) e, no ⋯, exportar como CSV e como PNG,
 * com os textos no idioma da página (`useChartBase`). É a alternativa
 * acessível ao gráfico: a tabela abre num `PassiveModal` nosso, com `table`
 * (os rótulos legíveis), e não no modal do pacote, que não leva o foco para
 * dentro nem o devolve, tem o "Close" em inglês e, sendo `position: fixed`
 * dentro do gráfico, ficaria preso numa grade com container query. O CSV
 * sai da mesma `table`. Espalhe `options` nas opções do gráfico e ponha
 * `modal` ao lado dele.
 */
export function useChartToolbar(label: string, table: ChartTable) {
  const t = useTranslations("Common.chart");
  const [open, setOpen] = useState(false);
  // O bloco do gráfico que abriu a tabela. Ao fechar, o foco volta ao botão
  // da tabela procurado nele na hora: um redesenho do gráfico recria os
  // botões da barra, e o botão que tinha o foco pode já não existir.
  const chart = useRef<Element | null>(null);
  const returnFocusTo = useMemo<RefObject<HTMLElement | null>>(
    () => ({
      get current() {
        return (
          chart.current?.querySelector<HTMLElement>(
            `button[id$="control-${TABLE_CONTROL}"]`,
          ) ?? null
        );
      },
    }),
    [],
  );
  const options = useMemo(
    () =>
      ({
        toolbar: {
          enabled: true,
          // O ícone da tabela à vista; o ⋯ com as exportações.
          numberOfIcons: 2,
          controls: [
            {
              type: "Custom",
              id: TABLE_CONTROL,
              title: t("showAsTable"),
              text: t("showAsTable"),
              iconSVG: { content: TABLE_ICON },
              // O pacote chama com o evento do clique (ou da tecla), que o
              // tipo dele não declara.
              clickFunction: ((event: Event) => {
                chart.current =
                  event.target instanceof Element
                    ? event.target.closest("[data-chart-toolbar]")
                    : null;
                setOpen(true);
              }) as () => void,
            },
            { type: "Export as CSV" },
            { type: "Export as PNG" },
          ],
        },
        tabularRepModal: {
          tableHeadingFormatter: () => table.headers,
          tableCellFormatter: () => table.rows,
        },
        fileDownload: { fileName: fileName(label) },
      }) satisfies BaseChartOptions,
    [t, label, table],
  );
  const modal = open ? (
    <PassiveModal
      title={label}
      size="md"
      onClose={() => setOpen(false)}
      returnFocusTo={returnFocusTo}
    >
      <ChartTableView label={label} table={table} />
    </PassiveModal>
  ) : null;
  return { options, modal };
}

/** A tabela do gráfico, na tabela estática do Carbon. */
function ChartTableView({
  label,
  table,
}: {
  label: string;
  table: ChartTable;
}) {
  return (
    <Table aria-label={label} size="sm" useZebraStyles={false}>
      <TableHead>
        <TableRow>
          {table.headers.map((header) => (
            <TableHeader key={header}>{header}</TableHeader>
          ))}
        </TableRow>
      </TableHead>
      <TableBody>
        {table.rows.map((row) => (
          <TableRow key={row.join("\u0000")}>
            {row.map((cell, i) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: a coluna é a posição.
              <TableCell key={i}>{cell}</TableCell>
            ))}
          </TableRow>
        ))}
      </TableBody>
    </Table>
  );
}
