import { useLocale, useTranslations } from "next-intl";

import { formatPercent } from "@/features/ratings/lib/format-percent";

/**
 * "75% (3 de 4)": a taxa com a amostra à vista, para quem lê saber quanto
 * ela vale; sem amostra, o traço.
 */
export function useRate() {
  const t = useTranslations("Statistics");
  const locale = useLocale();
  return (count: number, of: number) =>
    of === 0
      ? t("none")
      : t("rate", { percent: formatPercent(count, of, locale), count, of });
}

/**
 * "4 (57%)": o número e a parte que ele é da base (que a seção diz qual é),
 * para a coluna em que a contagem importa tanto quanto a taxa (os bans).
 */
export function useShare() {
  const t = useTranslations("Statistics");
  const locale = useLocale();
  return (count: number, of: number) =>
    of === 0
      ? String(count)
      : t("share", { count, percent: formatPercent(count, of, locale) });
}

/** "38%", ou o traço sem amostra. */
export function usePercent() {
  const t = useTranslations("Statistics");
  const locale = useLocale();
  return (count: number, of: number) =>
    of === 0 ? t("none") : formatPercent(count, of, locale);
}
