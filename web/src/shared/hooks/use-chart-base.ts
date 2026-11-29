// `TreemapChartOptions` é a `BaseChartOptions`, que o pacote não exporta.
import type { TreemapChartOptions as BaseChartOptions } from "@carbon/charts-react";
import { useLocale, useTranslations } from "next-intl";
import { useMemo, useSyncExternalStore } from "react";

const DARK = "(prefers-color-scheme: dark)";

/**
 * Avisa quando o tema muda: o do navegador ou o `data-theme` do `<html>`,
 * por quem quer que o mude (o `ThemeSwitcher`, o tema do Storybook, que o
 * põe depois da primeira renderização).
 */
function subscribeDark(onChange: () => void) {
  const query = window.matchMedia(DARK);
  query.addEventListener("change", onChange);
  const observer = new MutationObserver(onChange);
  observer.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ["data-theme"],
  });
  return () => {
    query.removeEventListener("change", onChange);
    observer.disconnect();
  };
}

/** O tema escuro está valendo: o escolhido ou, sem escolha, o do navegador. */
function readDark() {
  const theme = document.documentElement.dataset.theme;
  return (
    theme === "dark" || (theme !== "light" && window.matchMedia(DARK).matches)
  );
}

function useDark() {
  return useSyncExternalStore(subscribeDark, readDark, () => false);
}

/**
 * As opções que todo gráfico do Carbon Charts da `shared/ui` divide: o tema
 * seguindo o do site (`white` no claro, `g90`, a camada do `Panel`, no
 * escuro), sem animação, sem a barra de ferramentas (quem a quer liga com
 * `useChartToolbar`, que traz a tabela e a exportação), o rótulo para leitor
 * de tela e números, datas e os textos do pacote (o "Grupo" do tooltip, os
 * botões da barra) no idioma da página. Cada gráfico espalha isto nas opções
 * dele e põe os eixos, a legenda e a altura.
 *
 * `percent(60)` dá "60%" e `rate(3, 5)`, "60% · 3 de 5", no idioma da página
 * (o mesmo formato no tooltip, na tabela e no anel).
 */
export function useChartBase(label: string) {
  const locale = useLocale();
  const dark = useDark();
  const t = useTranslations("Common.chart");
  // Os mesmos objetos enquanto o idioma e o tema não mudam: as tabelas e as
  // opções que dependem deles não são refeitas a cada render.
  return useMemo(() => {
    const percentFormat = new Intl.NumberFormat(locale, {
      style: "percent",
      maximumFractionDigits: 0,
    });
    /** De 0 a 100, como o eixo dos gráficos em porcentagem. */
    const percent = (value: number) => percentFormat.format(value / 100);
    const rate = (count: number, total: number) =>
      t("rate", {
        percent: percent(total === 0 ? 0 : (count / total) * 100),
        count,
        total,
      });
    return {
      locale,
      percent,
      rate,
      base: {
        theme: dark ? "g90" : "white",
        animations: false,
        toolbar: { enabled: false },
        accessibility: { svgAriaLabel: label },
        locale: {
          code: locale,
          number: (value: number, language: string) =>
            value.toLocaleString(language),
          date: (value, language, format) =>
            value.toLocaleDateString(language, format),
          time: (value, language, format) =>
            value.toLocaleTimeString(language, format),
          translations: {
            group: t("group"),
            total: t("total"),
            toolbar: {
              showAsTable: t("showAsTable"),
              exportAsCSV: t("exportCsv"),
              exportAsPNG: t("exportPng"),
              moreOptions: t("moreOptions"),
            },
            tabularRep: { title: label, downloadAsCSV: t("exportCsv") },
          },
        },
      } satisfies BaseChartOptions,
    };
  }, [locale, dark, t, label]);
}
