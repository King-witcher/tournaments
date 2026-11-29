"use client";

import { type ReactNode, useOptimistic } from "react";

import { useSearchTransition } from "@/features/members/hooks/use-search-transition";
import { StatisticsQueryContext } from "../hooks/use-statistics-query";
import { type StatisticsQuery, statisticsHref } from "../lib/params";

type Props = {
  /** A página, sem filtro. */
  base: string;
  /** Os filtros que valem (os que a API aplicou). */
  query: StatisticsQuery;
  children: ReactNode;
};

/**
 * Os filtros da página para os campos e para o clique nas barras, dentro do
 * `SearchTransition`: a troca marca na hora (otimista) e o conteúdo fica em
 * esqueleto até a página nova chegar.
 */
export function StatisticsQueryProvider({ base, query, children }: Props) {
  const { navigate } = useSearchTransition();
  const [shown, setShown] = useOptimistic(query);
  const apply = (change: Partial<StatisticsQuery>) => {
    const next = { ...shown, ...change };
    const href = statisticsHref(base, next);
    if (href === statisticsHref(base, shown)) return;
    navigate(href, () => setShown(next));
  };
  return (
    <StatisticsQueryContext value={{ query: shown, apply }}>
      {children}
    </StatisticsQueryContext>
  );
}
