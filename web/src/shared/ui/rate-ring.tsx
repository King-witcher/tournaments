"use client";

import type { GaugeChartOptions } from "@carbon/charts-react";
import dynamic from "next/dynamic";
import { useTranslations } from "next-intl";
import { type ReactNode, useMemo } from "react";

import { useChartBase } from "@/shared/hooks/use-chart-base";
import styles from "./rate-ring.module.scss";

type Props = {
  /** O que a taxa mede ("Taxa de ban"), embaixo do anel. */
  label: string;
  /** Quantas vezes aconteceu (3 bans). */
  count: number;
  /** De quantas (5 séries com o mapa no pool); 0 mostra o traço. */
  total: number;
  /** A amostra com a unidade ("3 de 5 mapas"); sem ela, "3 de 5". */
  detail?: string;
};

/** O anel carregando, no tamanho dele. */
function RingLoading() {
  return <div aria-hidden className={styles.loading} />;
}

const Canvas = dynamic(() => import("./chart-canvas"), {
  ssr: false,
  loading: RingLoading,
});

/** Os anéis carregando: `count` deles, com o lugar do rótulo e da amostra. */
export function RateRingsSkeleton({ count }: { count: number }) {
  return (
    <div className={styles.rings}>
      {Array.from({ length: count }, (_, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: anéis iguais, sem identidade.
        <div key={i} className={styles.ring}>
          <RingLoading />
          <div aria-hidden className={styles.textLoading} />
        </div>
      ))}
    </div>
  );
}

/**
 * A taxa de uma coisa só, num anel com a porcentagem no meio (`GaugeChart`
 * `full` do Carbon Charts, o indicador de um valor de 0 a 100%): o mapa ou o
 * campeão filtrado (taxa de ban, de escolha, de vitória). Embaixo, o rótulo
 * e a amostra ("3 de 5 mapas"), que diz quanto a taxa vale: mostra com
 * qualquer amostra, ao contrário do ranking, que tem mínimo. Sem barra de
 * ferramentas: o número e a amostra já estão em texto. Vão num `RateRings`,
 * quatro numa linha na coluna larga e dois no celular.
 *
 * ```tsx
 * <RateRings>
 *   <RateRing label="Taxa de ban" count={3} total={5} detail="3 de 5 séries" />
 *   <RateRing label="Vence quem escolhe" count={2} total={2} />
 * </RateRings>
 * ```
 */
export function RateRing({ label, count, total, detail }: Props) {
  const t = useTranslations("Common.chart");
  const { base, percent, rate } = useChartBase(label);
  const empty = total === 0;
  const data = useMemo(
    () => [{ group: "value", value: empty ? 0 : (count / total) * 100 }],
    [empty, count, total],
  );
  const options = useMemo<GaugeChartOptions>(
    () => ({
      ...base,
      accessibility: { svgAriaLabel: `${label}: ${rate(count, total)}` },
      height: "100%",
      resizable: true,
      tooltip: { enabled: false },
      gauge: {
        type: "full",
        alignment: "center",
        // A porcentagem inteira num texto só, no formato do idioma: o "%" à
        // parte do pacote é posto pela largura do número medida antes de a
        // fonte carregar, e fica em cima dele. Sem amostra, o traço.
        showPercentageSymbol: false,
        numberFormatter: (n: number) => (empty ? "—" : percent(n)),
      },
    }),
    [base, label, rate, count, total, empty, percent],
  );
  return (
    <figure className={styles.ring}>
      <div className={styles.canvas}>
        <Canvas kind="gauge" data={data} options={options} />
      </div>
      <figcaption className={styles.caption}>
        <span className={styles.label}>{label}</span>
        <span className={styles.detail}>
          {detail ?? t("count", { count, total })}
        </span>
      </figcaption>
    </figure>
  );
}

/** Os `RateRing` lado a lado: quantos couberem com 8rem cada. */
export function RateRings({ children }: { children: ReactNode }) {
  return <div className={styles.rings}>{children}</div>;
}
