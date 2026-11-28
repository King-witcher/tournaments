"use client";

import { useLocale } from "next-intl";

import { useIsClient } from "@/shared/hooks/use-is-client";

type Props = {
  value: string;
  /**
   * Para a coluna de uma tabela: sem o ano quando é o deste ano ("28 de
   * nov."), e o dia e a hora completos no `title`, ao passar o mouse.
   */
  compact?: boolean;
};

/**
 * Só o dia de `value` (ISO), sem hora, no fuso e no idioma de quem vê: "membro
 * desde", datas de histórico. No servidor e até hidratar sai em UTC, que pode
 * ser o dia vizinho. Com hora, `LocalDateTime`.
 *
 * @example
 * <LocalDate value={f.created_at} compact />
 */
export function LocalDate({ value, compact }: Props) {
  const locale = useLocale();
  const isClient = useIsClient();
  const timeZone = isClient ? undefined : "UTC";
  const date = new Date(value);
  const sameYear = date.getFullYear() === new Date().getFullYear();
  const text = new Intl.DateTimeFormat(locale, {
    day: "numeric",
    month: "short",
    year: compact && sameYear ? undefined : "numeric",
    timeZone,
  }).format(date);
  const full = compact
    ? new Intl.DateTimeFormat(locale, {
        dateStyle: "long",
        timeStyle: "short",
        timeZone,
      }).format(date)
    : undefined;
  return (
    <time dateTime={value} title={full}>
      {text}
    </time>
  );
}
