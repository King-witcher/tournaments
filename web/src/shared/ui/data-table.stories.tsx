import { Add } from "@carbon/icons-react";
import type { Meta, StoryObj } from "@storybook/nextjs-vite";
import { useState } from "react";
import { expect, fn, userEvent, within } from "storybook/test";

import { Avatar } from "./avatar";
import { Button } from "./button";
import {
  DataTable,
  type DataTableColumn,
  type DataTableRow,
} from "./data-table";
import { OverflowActions } from "./overflow-actions";
import { StatusTag } from "./status-tag";

const NAMES = [
  "João Silva",
  "Ana Paula",
  "Lobo",
  "Mariana",
  "Rafael",
  "Camila",
  "Thiago",
  "Beatriz",
  "Gustavo",
  "Larissa",
];

const columns: DataTableColumn[] = [
  { key: "player", header: "Jogador" },
  { key: "community", header: "Comunidade", secondary: true },
  { key: "rating", header: "Rating", secondary: true },
  { key: "status", header: "Situação" },
];

// O esperado em texto; etiqueta só na exceção.
const STATUSES = [
  { status: null, label: "Check-in feito" },
  { status: null, label: "Inscrito" },
  { status: "cancelled", label: "Desistiu" },
] as const;

/** `count` jogadores de exemplo, com o nome na busca. */
function players(count: number): DataTableRow[] {
  return Array.from({ length: count }, (_, i) => {
    const name = `${NAMES[i % NAMES.length]} ${Math.floor(i / NAMES.length) + 1}`;
    const state = STATUSES[i % STATUSES.length];
    return {
      id: `player-${i}`,
      search: name,
      cells: {
        player: (
          <>
            <Avatar name={name} /> {name}
          </>
        ),
        community: i % 3 === 0 ? "Arena Sul" : "Quake RS",
        rating: String(1200 + ((i * 37) % 500)),
        status: state.status ? (
          <StatusTag status={state.status}>{state.label}</StatusTag>
        ) : (
          state.label
        ),
      },
    };
  });
}

const meta = {
  title: "Listas/DataTable",
  component: DataTable,
  args: {
    columns,
    rows: players(60),
    label: "Jogadores inscritos",
    title: "Inscritos",
    description: "Quem entrou no torneio.",
  },
  argTypes: {
    size: { control: "inline-radio", options: ["sm", "md", "lg"] },
    columns: { control: false },
    rows: { control: false },
    title: { control: "text" },
    description: { control: "text" },
    toolbar: { control: false },
    empty: { control: false },
  },
} satisfies Meta<typeof DataTable>;

export default meta;
type Story = StoryObj<typeof meta>;

/** Com mais de 25 linhas, a paginação aparece embaixo (25, 50 ou 100 por página). */
export const Default: Story = {};

/** Sem acento e sem maiúsculas: "joao" acha "João". Sem resultado, a tabela diz o que buscou. */
export const NoResults: Story = {
  play: async ({ canvasElement }) => {
    const canvas = within(canvasElement);
    const search = canvas.getByRole("searchbox");
    await userEvent.type(search, "zzz");
    await expect(search).toHaveValue("zzz");
  },
};

/** Com `href`, a célula principal vira link e a linha toda abre a página. */
export const RowLinks: Story = {
  args: {
    title: "Torneios",
    description: undefined,
    label: "Torneios da comunidade",
    columns: [
      { key: "name", header: "Torneio" },
      { key: "start", header: "Início", secondary: true },
      { key: "status", header: "Situação" },
    ],
    rows: [
      ["Copa Arena Sul", "12/11, 21h", "in_progress", "Em andamento"],
      ["Duelo de sexta", "15/11, 20h", "registration", "Inscrições abertas"],
      ["Liga de inverno", "20/11, 19h", "check_in", "Check-in"],
      ["Mata-mata 2v2", "01/12, 21h", "draft", "Rascunho"],
      ["Copa do Sul", "03/10, 21h", "finished", "Encerrado"],
    ].map(([name, start, status, label], i) => ({
      id: `torneio-${i}`,
      search: name,
      href: `/arena-sul/${i}`,
      cells: {
        name,
        start,
        status:
          status === "draft" ? (
            <StatusTag status="neutral">{label}</StatusTag>
          ) : (
            label
          ),
      },
    })),
  },
};

/** Barra com a ação primária e o ⋯ por linha (última coluna, sem título). */
export const WithActions: Story = {
  args: {
    rows: players(30).map((row, i) => ({
      ...row,
      actions: (
        <OverflowActions
          items={[
            { label: "Ver perfil", onSelect: fn() },
            {
              label: "Remover",
              destructive: true,
              onSelect: fn(),
              confirm: { question: `Remover ${NAMES[i % NAMES.length]}?` },
            },
          ]}
        />
      ),
    })),
    toolbar: (
      <Button renderIcon={Add} onClick={fn()}>
        Inscrever
      </Button>
    ),
  },
};

/**
 * Clique direito na linha: as mesmas ações do ⋯ (o menu é atalho; o ⋯ as
 * deixa à vista). Sobre o link do nome, fica o menu do navegador.
 */
export const WithContextMenu: Story = {
  args: {
    rows: players(10).map((row, i) => {
      const items = [
        { label: "Ver perfil", onSelect: fn() },
        {
          label: "Remover",
          destructive: true,
          onSelect: fn(),
          confirm: { question: `Remover ${NAMES[i % NAMES.length]}?` },
        },
      ];
      return {
        ...row,
        href: "/",
        actions: <OverflowActions items={items} />,
        contextMenu: { label: "Ações do jogador", items },
      };
    }),
  },
};

/** Linha baixa, para tabela com muitas linhas. */
export const Small: Story = { args: { size: "sm" } };

export const Large: Story = { args: { size: "lg" } };

/** Sem título nem descrição: só a barra e a tabela. */
export const WithoutTitle: Story = {
  args: { title: undefined, description: undefined },
};

/** Poucas linhas: sem paginação. */
export const FewRows: Story = { args: { rows: players(5) } };

/** Sem linhas: o estado e o próximo passo; a ação da barra continua nela. */
export const Empty: Story = {
  args: {
    rows: [],
    empty: {
      text: "Nenhum inscrito.",
      action: <Button onClick={fn()}>Inscrever</Button>,
    },
  },
};

/** Sem linhas e sem `empty`: só a barra, quando a ação dela basta. */
export const EmptyToolbarOnly: Story = {
  args: {
    rows: [],
    toolbar: (
      <Button renderIcon={Add} onClick={fn()}>
        Gerar link
      </Button>
    ),
  },
};

/** No celular, as colunas `secondary` (comunidade e rating) somem. */
export const Phone: Story = {
  args: { rows: players(30) },
  globals: { viewport: { value: "phone", isRotated: false } },
};

/** Lista curta (as últimas séries): sem a busca na barra. */
export const NotSearchable: Story = {
  args: { rows: players(5), searchable: false },
};

/**
 * Paginada pela API: as linhas são a página atual, a paginação não tem "por
 * página" e não há busca. Aqui a troca só fica no estado da história; na
 * página, muda o endereço.
 */
export const ServerPaging: Story = {
  render: function ServerPagingStory(args) {
    const all = players(60);
    const [page, setPage] = useState(1);
    return (
      <DataTable
        {...args}
        rows={all.slice((page - 1) * 25, page * 25)}
        paging={{
          page,
          pageSize: 25,
          totalItems: all.length,
          onPageChange: setPage,
        }}
      />
    );
  },
};

/**
 * Linhas que expandem: o detalhe que não cabe nas colunas (aqui, o que mudou)
 * abre embaixo da linha pelo chevron; a linha sem detalhe fica sem ele.
 */
export const ExpandableRows: Story = {
  args: {
    rows: players(6).map((row, i) =>
      i % 2 === 0
        ? {
            ...row,
            expanded: (
              <p>
                Rating: {1200 + i * 10} → {1250 + i * 10}
              </p>
            ),
          }
        : row,
    ),
    searchable: false,
  },
};

/**
 * Filtro de fora da tabela (aqui, só quem desistiu), aplicado depois da
 * busca: a busca continua na barra mesmo com a tabela vazia pelo filtro.
 */
export const ExternalFilter: Story = {
  args: {
    rows: players(12),
    filter: (row) => Number(row.id.split("-")[1]) % 3 === 2,
    filterEmpty: "Ninguém desistiu.",
  },
};

const MAPS = [
  { name: "Blood Covenant", played: 14, banned: 3, pickWins: 0.64 },
  { name: "Awoken", played: 11, banned: 6, pickWins: 0.45 },
  { name: "Ruins of Sarnath", played: 11, banned: 1, pickWins: 0.55 },
  { name: "Corrupted Keep", played: 8, banned: 9, pickWins: 0.5 },
  { name: "Vale of Pnath", played: 5, banned: 2 },
  { name: "Église de Lumière", played: 2, banned: 12, pickWins: 1 },
];

/**
 * Ordenável: `sortable` na coluna e o valor no `sort` da linha; o clique no
 * cabeçalho vai de crescente a decrescente e a sem ordem. Abre pelos mais
 * jogados (`defaultSort`); o mapa sem "Vitória de quem escolhe" vai para o
 * fim nos dois sentidos, e o nome compara no idioma ("Église" junto do "E").
 */
export const Sortable: Story = {
  args: {
    title: "Mapas",
    description: undefined,
    label: "Mapas do torneio",
    searchable: false,
    defaultSort: { key: "played", direction: "DESC" },
    columns: [
      { key: "map", header: "Mapa", sortable: true },
      { key: "played", header: "Jogado", sortable: true },
      { key: "banned", header: "Banido", sortable: true },
      {
        key: "pickWins",
        header: "Vitória de quem escolhe",
        sortable: true,
        secondary: true,
      },
    ],
    rows: MAPS.map((map) => ({
      id: map.name,
      cells: {
        map: map.name,
        played: map.played,
        banned: map.banned,
        pickWins:
          map.pickWins === undefined
            ? "—"
            : `${Math.round(map.pickWins * 100)}%`,
      },
      sort: {
        map: map.name,
        played: map.played,
        banned: map.banned,
        ...(map.pickWins !== undefined && { pickWins: map.pickWins }),
      },
    })),
  },
};
