"use client";

import { useTranslations } from "next-intl";

import { Button } from "@/shared/ui/button";
import { ComboBox } from "@/shared/ui/combo-box";
import { Dropdown } from "@/shared/ui/dropdown";
import { FormRow } from "@/shared/ui/form-row";
import { useStatisticsQuery } from "../hooks/use-statistics-query";
import type { FilterField, FilterOption } from "../lib/filter-fields";
import { CLEARABLE, type StatisticsQuery } from "../lib/params";
import styles from "./statistics-filters.module.scss";

/** Os filtros de número no endereço; os outros são slugs. */
const NUMERIC = new Set<keyof StatisticsQuery>([
  "team_size",
  "stage",
  "player",
  "team",
]);

/** O valor da opção como fica no endereço (`""` tira o filtro). */
function toQuery(param: keyof StatisticsQuery, value: string | undefined) {
  if (value === undefined || value === "") return undefined;
  return NUMERIC.has(param) ? Number(value) : value;
}

/**
 * Os filtros no topo das estatísticas, que valem para a página inteira e se
 * combinam: os campos lado a lado (quatro na página larga, um no celular) e,
 * com algum filtro, "Limpar filtros" embaixo. Cada troca muda o endereço e
 * marca na hora; o conteúdo fica em esqueleto até chegar. Clicar numa barra
 * de mapa ou de campeão é um atalho para o filtro dele; o campo é o caminho
 * principal e acessível.
 */
export function StatisticsFilters({ fields }: { fields: FilterField[] }) {
  const t = useTranslations("Statistics.filters");
  const { query, apply } = useStatisticsQuery();
  if (fields.length === 0) return null;
  const current = (param: keyof StatisticsQuery) => {
    const value = query[param];
    return value === undefined ? "" : String(value);
  };
  const filtered = CLEARABLE.some((key) => query[key] !== undefined);
  const set = (param: keyof StatisticsQuery, value: string | undefined) =>
    apply({ [param]: toQuery(param, value) });

  return (
    <div className={styles.filters}>
      <FormRow columns={4}>
        {fields.map((field) => {
          const selected =
            field.options.find((o) => o.value === current(field.param)) ?? null;
          return field.kind === "select" ? (
            <Dropdown<FilterOption>
              key={field.param}
              titleText={field.label}
              label={selected?.label ?? ""}
              items={field.options}
              itemToString={(item) => item?.label ?? ""}
              selectedItem={selected ?? undefined}
              onChange={({ selectedItem }) =>
                selectedItem && set(field.param, selectedItem.value)
              }
            />
          ) : (
            <ComboBox<FilterOption>
              key={field.param}
              titleText={field.label}
              placeholder={t("any")}
              items={field.options}
              itemToString={(item) => item?.label ?? ""}
              selectedItem={selected}
              onChange={({ selectedItem }) =>
                set(field.param, selectedItem?.value)
              }
            />
          );
        })}
      </FormRow>
      {filtered && (
        <div>
          <Button
            kind="ghost"
            onClick={() =>
              apply(
                Object.fromEntries(CLEARABLE.map((key) => [key, undefined])),
              )
            }
          >
            {t("clear")}
          </Button>
        </div>
      )}
    </div>
  );
}
