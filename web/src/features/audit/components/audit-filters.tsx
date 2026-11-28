"use client";

import { useTranslations } from "next-intl";
import { useOptimistic } from "react";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import { slugChars } from "@/shared/lib/input-filters";
import { Button } from "@/shared/ui/button";
import { ComboBox } from "@/shared/ui/combo-box";
import { DismissibleTag } from "@/shared/ui/dismissible-tag";
import { FormRow } from "@/shared/ui/form-row";
import { TextInput } from "@/shared/ui/text-input";
import type { AuditScope } from "../lib/actions";
import { type AuditQuery, auditHref, isFiltered } from "../lib/audit-query";
import { AuditActionSelect } from "./audit-action-select";
import styles from "./audit-filters.module.scss";
import { AuditPeriodFilter } from "./audit-period-filter";

export type FilterItem = { id: string; label: string };

/** Um filtro sem campo (o id que um link da tabela aplicou), como etiqueta. */
export type FilterTag = { key: string; label: string; clear: AuditQuery };

type Props = {
  scope: AuditScope;
  base: string;
  query: AuditQuery;
  /** Na comunidade: os membros e os torneios para escolher. */
  people?: FilterItem[];
  tournaments?: FilterItem[];
  tags?: FilterTag[];
};

/**
 * Os filtros do registro, acima da tabela: pessoa e torneio (na comunidade),
 * comunidade pelo endereço (na administração), ação e período; na conta, só
 * o período. Cada um troca o endereço (a tabela recomeça em esqueleto); o
 * campo mostra a escolha na hora. Os filtros que um link da tabela pôs
 * ficam em etiquetas, com o X para tirar, e "Limpar filtros" tira todos.
 */
export function AuditFilters({
  scope,
  base,
  query,
  people,
  tournaments,
  tags = [],
}: Props) {
  const t = useTranslations("Audit.filters");
  const { navigate } = useSearchTransition();
  const [shown, setShown] = useOptimistic(query);
  const go = (change: AuditQuery) => {
    const next = { ...shown, ...change };
    const href = auditHref(base, next);
    if (href === auditHref(base, shown)) return;
    navigate(href, () => setShown(next));
  };
  const find = (items: FilterItem[], id: string | undefined) =>
    items.find((item) => item.id === id) ?? null;

  return (
    <div className={styles.filters}>
      {scope !== "account" && (
        <FormRow columns={4}>
          {people && (
            <ComboBox<FilterItem>
              titleText={t("person")}
              placeholder={t("anyone")}
              items={people}
              selectedItem={find(people, shown.person?.toString())}
              itemToString={(item) => item?.label ?? ""}
              onChange={({ selectedItem }) =>
                go({
                  person: selectedItem ? Number(selectedItem.id) : undefined,
                })
              }
            />
          )}
          {scope === "admin" && (
            <TextInput
              key={shown.tenant ?? ""}
              labelText={t("tenant")}
              placeholder={t("tenantPlaceholder")}
              defaultValue={shown.tenant ?? ""}
              filter={slugChars}
              onBlur={(event) =>
                go({ tenant: event.target.value || undefined })
              }
              onKeyDown={(event) => {
                if (event.key === "Enter") {
                  go({ tenant: event.currentTarget.value || undefined });
                }
              }}
            />
          )}
          <AuditActionSelect
            scope={scope}
            value={shown.action}
            onChange={(action) => go({ action })}
          />
          {tournaments && (
            <ComboBox<FilterItem>
              titleText={t("tournament")}
              placeholder={t("anyTournament")}
              items={tournaments}
              selectedItem={find(tournaments, shown.tournament)}
              itemToString={(item) => item?.label ?? ""}
              onChange={({ selectedItem }) =>
                go({ tournament: selectedItem?.id })
              }
            />
          )}
        </FormRow>
      )}
      <FormRow columns={2}>
        <AuditPeriodFilter
          key={`${shown.from}-${shown.to}`}
          from={shown.from}
          to={shown.to}
          onChange={go}
        />
      </FormRow>
      {(tags.length > 0 || isFiltered(shown)) && (
        <div className={styles.applied}>
          {tags.map((tag) => (
            <DismissibleTag
              key={tag.key}
              text={tag.label}
              onClose={() => go(tag.clear)}
            />
          ))}
          {isFiltered(shown) && (
            <Button kind="ghost" onClick={() => go(CLEARED)}>
              {t("clear")}
            </Button>
          )}
        </div>
      )}
    </div>
  );
}

const CLEARED: AuditQuery = {
  person: undefined,
  action: undefined,
  tournament: undefined,
  tenant: undefined,
  tenantId: undefined,
  tournamentId: undefined,
  from: undefined,
  to: undefined,
};
