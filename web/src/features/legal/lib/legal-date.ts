import type { Locale } from "next-intl";

/**
 * A data de uma versão por extenso ("28 de novembro de 2026"), em UTC: é um
 * dia do calendário, igual para todo mundo, na página e no PDF.
 */
export function formatLegalDate(date: Date, locale: Locale) {
  return new Intl.DateTimeFormat(locale, {
    dateStyle: "long",
    timeZone: "UTC",
  }).format(date);
}
