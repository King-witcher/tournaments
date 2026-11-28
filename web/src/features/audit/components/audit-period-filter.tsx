"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { useIsClient } from "@/shared/hooks/use-is-client";
import { dateOfPlain, plainDateOf } from "@/shared/lib/plain-date";
import { DateRangePicker } from "@/shared/ui/date-range-picker";

type Range = [string | null, string | null];

type Props = {
  /** Desde (ISO, inclusive) e antes de (ISO, exclusive). */
  from?: string;
  to?: string;
  onChange: (period: { from?: string; to?: string }) => void;
};

/** O dia ("AAAA-MM-DD") seguinte, no fuso do navegador. */
function nextDay(plain: string) {
  const date = dateOfPlain(plain);
  date.setDate(date.getDate() + 1);
  return date;
}

/**
 * O período, em dias inteiros no fuso de quem vê: do começo do primeiro dia
 * ao fim do último. Filtra quando as duas pontas estão escolhidas (ou as
 * duas apagadas); com só o começo, espera o fim. No servidor, sem o fuso,
 * os campos ficam vazios até hidratar.
 */
export function AuditPeriodFilter({ from, to, onChange }: Props) {
  const t = useTranslations("Audit.filters");
  const isClient = useIsClient();
  const shown: Range = isClient
    ? [
        from ? plainDateOf(new Date(from)) : null,
        to ? plainDateOf(new Date(Date.parse(to) - 1)) : null,
      ]
    : [null, null];
  // A ponta escolhida enquanto a outra falta.
  const [partial, setPartial] = useState<Range | null>(null);

  return (
    <DateRangePicker
      startLabelText={t("from")}
      endLabelText={t("to")}
      value={partial ?? shown}
      onChange={([start, end]) => {
        if (start && end) {
          setPartial(null);
          onChange({
            from: dateOfPlain(start).toISOString(),
            to: nextDay(end).toISOString(),
          });
        } else if (!start && !end) {
          setPartial(null);
          onChange({ from: undefined, to: undefined });
        } else {
          setPartial([start, end]);
        }
      }}
    />
  );
}
