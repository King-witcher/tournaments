"use client";

import { useTranslations } from "next-intl";
import {
  Fragment,
  type MouseEvent,
  type ReactNode,
  type RefObject,
  useId,
  useRef,
  useState,
} from "react";

import { type Href, useRouter } from "@/i18n/navigation";
import { cn } from "@/shared/lib/cn";
import {
  Table,
  TableBody,
  TableCell,
  TableContainer,
  TableExpandedRow,
  TableExpandHeader,
  TableExpandRow,
  TableHead,
  TableHeader,
  TableRow,
  TableToolbar,
  TableToolbarContent,
  TableToolbarSearch,
} from "./carbon/data-table";
import { ContextMenu } from "./context-menu";
import styles from "./data-table.module.scss";
import { EmptyState } from "./empty-state";
import { Link } from "./link";
import { Pagination } from "./pagination";
import type { MenuEntry } from "./use-menu-actions";

export type DataTableColumn = {
  key: string;
  header: ReactNode;
  /** Some no celular (até `md`). Deixe sem para a principal e a de estado. */
  secondary?: boolean;
};

export type DataTableRow = {
  id: string;
  /** O conteúdo de cada coluna, pela `key` (texto, `StatusTag`, `Avatar`…). */
  cells: Record<string, ReactNode>;
  /** Texto em que a busca procura (nome, apelido…); sem ele, a linha não é filtrada. */
  search?: string;
  /** A linha abre esta página: a célula principal vira link. */
  href?: Href;
  /**
   * Ações da linha: um `OverflowActions` e, antes dele, a ação de todo dia
   * só com ícone (`IconButton` ghost `sm`), a ação inline do Carbon.
   */
  actions?: ReactNode;
  /**
   * O menu do clique direito na linha (`ContextMenu`): atalho para as ações
   * dela, que precisam estar também à vista (o ⋯ de `actions` cumpre). Sobre
   * um link da linha, o clique direito continua o do navegador (abrir numa aba
   * nova).
   */
  contextMenu?: { label: string; items: MenuEntry[] };
  /**
   * O que a linha mostra ao expandir: o detalhe que não cabe nas colunas (o
   * antes e o depois de uma mudança). Com alguma linha assim, a tabela ganha
   * a coluna do chevron, e a linha sem detalhe fica sem o botão.
   */
  expanded?: ReactNode;
};

type Props = {
  columns: DataTableColumn[];
  rows: DataTableRow[];
  /** O que a tabela é, para leitor de tela (e título, com `title`). */
  label: string;
  title?: ReactNode;
  description?: ReactNode;
  /** A coluna que vira link quando a linha tem `href`; padrão, a primeira. */
  primaryColumn?: string;
  /** Ação da barra (ex.: "Convidar", primária), à direita da busca; a barra fica no lugar também sem linhas. */
  toolbar?: ReactNode;
  /**
   * Um filtro de fora da tabela (o estado num `ContentSwitcher` em cima), aplicado
   * depois da busca: a busca e a barra continuam à vista mesmo com o filtro
   * deixando a tabela vazia, que mostra `filterEmpty`.
   */
  filter?: (row: DataTableRow) => boolean;
  /** O que diz a tabela vazia pelo `filter`, sem busca ("Nenhum chamado aberto."). */
  filterEmpty?: ReactNode;
  /** Sem nenhuma linha: o que falta e o próximo passo (a ação da barra, se houver, continua nela). Sem ele, só a barra aparece (quando a ação dela basta). */
  empty?: { text: ReactNode; action?: ReactNode };
  size?: "sm" | "md" | "lg";
  /**
   * Com a busca na barra (o padrão). Sem ela, a lista curta que não precisa
   * de busca (as últimas séries) e a paginada pela API (`paging`), em que a
   * busca só acharia na página.
   */
  searchable?: boolean;
  /**
   * Sem a paginação no cliente: todas as linhas à vista, para a lista que
   * cresce embaixo com "Carregar mais" (o registro de auditoria).
   */
  paginated?: boolean;
  /**
   * A paginação é da API: `rows` é só a página `page` (de 1 em diante) de
   * `totalItems`, com `pageSize` fixo; trocar de página chama `onPageChange`
   * (que muda o endereço). Sem busca.
   */
  paging?: {
    page: number;
    pageSize: number;
    totalItems: number;
    onPageChange: (page: number) => void;
  };
};

const PAGE_SIZES = [25, 50, 100];

/** Sem acento e em minúsculas: "Joao" acha "João". */
function normalize(text: string) {
  return text
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();
}

/**
 * Lista grande (inscritos, membros, torneios da comunidade):
 * `DataTable` do Carbon com busca na barra, paginação no cliente (25, 50 ou
 * 100 por página), linha que abre página, ações por linha e estado vazio com
 * o próximo passo. As células chegam prontas (Server Component pode montar as
 * linhas). Lista que a API pagina (`paging`): as linhas são a página, a
 * `Pagination` troca de página pelo endereço, e não há busca. Lista curta:
 * `searchable={false}`. Detalhe que não cabe nas colunas: `expanded` na
 * linha, que ganha o chevron do Carbon e abre embaixo dela (a linha que
 * expande não abre página pelo clique). Clique direito: `contextMenu` na
 * linha. Botão, campo ou menu numa célula não abrem a linha, nem o clique
 * num Modal aberto por ela (a confirmação do ⋯). Carregando: `TableSkeleton`.
 */
export function DataTable({
  columns,
  rows,
  label,
  title,
  description,
  primaryColumn,
  toolbar,
  empty,
  filter,
  filterEmpty,
  size = "md",
  searchable = true,
  paginated = true,
  paging,
}: Props) {
  const t = useTranslations("Common.table");
  const router = useRouter();
  const [query, setQuery] = useState("");
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(PAGE_SIZES[0]);
  const [open, setOpen] = useState<ReadonlySet<string>>(() => new Set());
  const detailPrefix = useId();
  const toggle = (id: string) =>
    setOpen((current) => {
      const next = new Set(current);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  const primary = primaryColumn ?? columns[0]?.key;
  const hasActions = rows.some((row) => row.actions !== undefined);
  const expandable = rows.some((row) => row.expanded !== undefined);
  // O detalhe ocupa a linha inteira: as colunas, a do chevron e a das ações.
  const span = columns.length + 1 + (hasActions ? 1 : 0);
  // A barra fica montada quando as linhas vão de 0 para 1 e de volta (a ação
  // não perde o foco); a busca só aparece com linhas, e sem ação nem linhas
  // não há o que mostrar nela.
  const searching = searchable && !paging;
  const showBar = (searching && rows.length > 0) || toolbar !== undefined;

  const needle = normalize(query.trim());
  const searched = needle
    ? rows.filter(
        (row) =>
          row.search === undefined || normalize(row.search).includes(needle),
      )
    : rows;
  const filtered = filter ? searched.filter(filter) : searched;
  const lastPage = Math.max(1, Math.ceil(filtered.length / pageSize));
  const current = Math.min(page, lastPage);
  const visible = paging
    ? rows
    : !paginated
      ? filtered
      : filtered.slice((current - 1) * pageSize, current * pageSize);

  // Clique fora do link e dos botões da linha leva ao mesmo lugar do link.
  const openRow = (row: DataTableRow) => (event: MouseEvent) => {
    if (row.href === undefined) return;
    const target = event.target as HTMLElement;
    // O clique num portal aberto pela linha (o Modal da confirmação, o menu)
    // chega à linha pela árvore do React, não pela página.
    if (!(event.currentTarget as Element).contains(target)) return;
    if (
      target.closest(
        "a, button, input, select, textarea, [role='menu'], [data-no-row-link]",
      )
    )
      return;
    router.push(row.href);
  };

  return (
    <TableContainer
      title={title}
      description={description}
      className={styles.container}
    >
      {showBar && (
        <TableToolbar aria-label={label}>
          <TableToolbarContent>
            {searching && rows.length > 0 && (
              <TableToolbarSearch
                persistent
                labelText={t("search")}
                placeholder={t("search")}
                closeButtonLabelText={t("clearSearch")}
                onChange={(event) => {
                  setQuery(event === "" ? "" : event.target.value);
                  setPage(1);
                }}
              />
            )}
            {toolbar}
          </TableToolbarContent>
        </TableToolbar>
      )}
      {rows.length === 0 ? (
        empty && <EmptyState action={empty.action}>{empty.text}</EmptyState>
      ) : filtered.length === 0 ? (
        // Busca (ou filtro) sem resultado: o estado vazio no lugar da tabela,
        // sem os cabeçalhos (o estado vazio de tabela do Carbon).
        <EmptyState>
          {needle || filterEmpty === undefined
            ? t("noResults", { query: query.trim() })
            : filterEmpty}
        </EmptyState>
      ) : (
        <Table aria-label={label} size={size} className={styles.table}>
          <TableHead>
            <TableRow>
              {expandable && <TableExpandHeader aria-label={t("details")} />}
              {columns.map((column) => (
                <TableHeader
                  key={column.key}
                  className={cn(column.secondary && styles.secondary)}
                >
                  {column.header}
                </TableHeader>
              ))}
              {hasActions && (
                <TableHeader className={styles.actions}>
                  <span className={styles.visuallyHidden}>{t("actions")}</span>
                </TableHeader>
              )}
            </TableRow>
          </TableHead>
          <TableBody>
            {visible.map((row) => {
              const cells = (
                <>
                  {columns.map((column) => (
                    <TableCell
                      key={column.key}
                      className={cn(column.secondary && styles.secondary)}
                    >
                      {row.href !== undefined && column.key === primary ? (
                        <Link href={row.href}>{row.cells[column.key]}</Link>
                      ) : (
                        row.cells[column.key]
                      )}
                    </TableCell>
                  ))}
                  {hasActions && (
                    <TableCell className={styles.actions}>
                      {row.actions}
                    </TableCell>
                  )}
                </>
              );
              const rowClass = cn(row.href !== undefined && styles.linkRow);
              if (row.expanded === undefined) {
                return (
                  <MenuRow key={row.id} menu={row.contextMenu}>
                    {(ref, onContextMenuCapture) => (
                      <TableRow
                        ref={ref}
                        className={rowClass}
                        onClick={openRow(row)}
                        onContextMenuCapture={onContextMenuCapture}
                      >
                        {/* Sem detalhe, a célula do chevron vazia mantém as colunas alinhadas. */}
                        {expandable && <TableCell />}
                        {cells}
                      </TableRow>
                    )}
                  </MenuRow>
                );
              }
              const isOpen = open.has(row.id);
              const toggleLabel = t(isOpen ? "hideDetails" : "showDetails");
              const detailId = `${detailPrefix}-${row.id}`;
              return (
                <Fragment key={row.id}>
                  <MenuRow menu={row.contextMenu}>
                    {(ref, onContextMenuCapture) => (
                      <TableExpandRow
                        // O tipo do Carbon diz célula; o elemento é a `<tr>`.
                        ref={ref as unknown as RefObject<HTMLTableCellElement>}
                        onContextMenuCapture={onContextMenuCapture}
                        className={rowClass}
                        aria-label={toggleLabel}
                        expandIconDescription={toggleLabel}
                        aria-controls={detailId}
                        isExpanded={isOpen}
                        onExpand={() => toggle(row.id)}
                      >
                        {cells}
                      </TableExpandRow>
                    )}
                  </MenuRow>
                  {isOpen && (
                    <TableExpandedRow id={detailId} colSpan={span}>
                      {row.expanded}
                    </TableExpandedRow>
                  )}
                </Fragment>
              );
            })}
          </TableBody>
        </Table>
      )}
      {paging
        ? paging.totalItems > paging.pageSize && (
            <Pagination
              page={paging.page}
              pageSize={paging.pageSize}
              pageSizes={[paging.pageSize]}
              pageSizeInputDisabled
              totalItems={paging.totalItems}
              size={size}
              onChange={(next) => paging.onPageChange(next.page)}
            />
          )
        : paginated &&
          filtered.length > PAGE_SIZES[0] && (
            <Pagination
              page={current}
              pageSize={pageSize}
              pageSizes={PAGE_SIZES}
              totalItems={filtered.length}
              size={size}
              onChange={(next) => {
                setPage(next.page);
                setPageSize(next.pageSize);
              }}
            />
          )}
    </TableContainer>
  );
}

type MenuRowProps = {
  menu: DataTableRow["contextMenu"];
  children: (
    ref: RefObject<HTMLTableRowElement | null>,
    onContextMenuCapture: (event: MouseEvent) => void,
  ) => ReactNode;
};

/**
 * A linha (`children`, que recebe a ref da `<tr>`) e, com `menu`, o
 * `ContextMenu` dela ao lado: ele só desenha num portal, então não entra na
 * tabela. Sobre um link, o clique direito para antes de chegar à linha (a
 * captura do React roda antes do ouvinte do Carbon na `<tr>`) e fica o menu
 * do navegador.
 */
function MenuRow({ menu, children }: MenuRowProps) {
  const ref = useRef<HTMLTableRowElement>(null);
  const keepBrowserMenu = (event: MouseEvent) => {
    if (menu && (event.target as Element).closest("a")) event.stopPropagation();
  };
  return (
    <>
      {children(ref, keepBrowserMenu)}
      {menu && (
        <ContextMenu trigger={ref} label={menu.label} items={menu.items} />
      )}
    </>
  );
}
