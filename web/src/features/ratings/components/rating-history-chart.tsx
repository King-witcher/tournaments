"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import type { components } from "@/shared/api/schema";
import { ContentSwitcher } from "@/shared/ui/content-switcher";
import { LineChart } from "@/shared/ui/line-chart";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import { pointsByGame, pointsByTournament } from "../lib/rating-history-points";
import styles from "./rating-history-chart.module.scss";

type Axis = "game" | "tournament" | "date";

type Props = {
  history: components["schemas"]["RatingPoint"][];
  /** O nome de cada torneio no idioma de quem vê, pelo slug. */
  tournamentNames: Record<string, string>;
};

/**
 * "Evolução do rating" na Visão geral da pessoa: o rating depois de cada
 * partida que contou e de cada ajuste (o histórico inteiro, que a API manda
 * em ordem), com o eixo horizontal à escolha num `ContentSwitcher` em cima
 * do gráfico, só no cliente: por partida (o padrão; o ajuste é o degrau na
 * partida antes dele), por torneio (o rating depois da última partida de
 * cada um, e "Agora" se houve ajuste depois) ou por data. Por data sozinho
 * engana: os torneios são um por ano, e o gráfico fica em saltos. Sem
 * nenhum ponto, quem chama não mostra a seção.
 */
export function RatingHistoryChart({ history, tournamentNames }: Props) {
  const t = useTranslations("Member.evolution");
  const [axis, setAxis] = useState<Axis>("game");
  const group = t("value");
  const chart = { label: t("label"), valueTitle: group };

  return (
    <Panel>
      <Section title={t("title")}>
        <div className={styles.axis}>
          <ContentSwitcher<Axis>
            aria-label={t("axis")}
            value={axis}
            onChange={setAxis}
            options={[
              { value: "game", text: t("game") },
              { value: "tournament", text: t("tournament") },
              { value: "date", text: t("date") },
            ]}
          />
        </div>
        {axis === "game" && (
          <LineChart
            {...chart}
            axis={{ kind: "index", title: t("game") }}
            points={pointsByGame(history).map((p) => ({ group, ...p }))}
          />
        )}
        {axis === "tournament" && (
          <LineChart
            {...chart}
            axis={{ kind: "labels", title: t("tournament") }}
            points={pointsByTournament(history, tournamentNames, t("now")).map(
              (p) => ({ group, ...p }),
            )}
          />
        )}
        {axis === "date" && (
          <LineChart
            {...chart}
            points={history.map((p) => ({
              group,
              date: p.at,
              value: p.rating,
            }))}
          />
        )}
      </Section>
    </Panel>
  );
}
