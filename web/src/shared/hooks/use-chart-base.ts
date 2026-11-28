// `TreemapChartOptions` é a `BaseChartOptions`, que o pacote não exporta.
import type { TreemapChartOptions as BaseChartOptions } from "@carbon/charts-react";
import { useLocale, useTranslations } from "next-intl";
import { useSyncExternalStore } from "react";

import { useTheme } from "./use-theme";

const DARK = "(prefers-color-scheme: dark)";

function subscribeDark(onChange: () => void) {
  const query = window.matchMedia(DARK);
  query.addEventListener("change", onChange);
  return () => query.removeEventListener("change", onChange);
}

/** O tema escuro está valendo: o escolhido ou, sem escolha, o do navegador. */
function useDark() {
  const { theme } = useTheme();
  const systemDark = useSyncExternalStore(
    subscribeDark,
    () => window.matchMedia(DARK).matches,
    () => false,
  );
  return theme === "dark" || (theme === "system" && systemDark);
}

/**
 * As opções que todo gráfico do Carbon Charts da `shared/ui` divide: o tema
 * seguindo o do site (`white` no claro, `g90`, a camada do `Panel`, no
 * escuro), sem animação, sem a barra de ferramentas, o rótulo para leitor de
 * tela e números, datas e o "Grupo" do tooltip no idioma da página. Cada
 * gráfico espalha isto nas opções dele e põe os eixos, a legenda e a altura.
 */
export function useChartBase(label: string) {
  const locale = useLocale();
  const dark = useDark();
  const t = useTranslations("Common.chart");
  return {
    locale,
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
        translations: { group: t("group") },
      },
    } satisfies BaseChartOptions,
  };
}
