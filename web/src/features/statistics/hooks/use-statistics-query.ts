"use client";

import { createContext, useContext } from "react";

import type { StatisticsQuery } from "../lib/params";

type StatisticsQueryContext = {
  /** Os filtros à vista (já com a troca que está no ar). */
  query: StatisticsQuery;
  /** Muda filtros e vai ao endereço novo; o mesmo endereço não navega. */
  apply: (change: Partial<StatisticsQuery>) => void;
};

export const StatisticsQueryContext =
  createContext<StatisticsQueryContext | null>(null);

/** Os filtros da página de estatísticas (`StatisticsQueryProvider` em volta). */
export function useStatisticsQuery() {
  const context = useContext(StatisticsQueryContext);
  if (!context) {
    throw new Error("useStatisticsQuery fora de StatisticsQueryProvider");
  }
  return context;
}
