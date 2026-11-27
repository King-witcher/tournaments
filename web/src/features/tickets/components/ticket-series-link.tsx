import { useTranslations } from "next-intl";

import { useMatchLabels } from "@/features/matches/hooks/use-match-labels";
import type { components } from "@/shared/api/schema";
import { Link } from "@/shared/ui/link";

/**
 * A série de onde o chamado foi aberto (pelo "Relatar problema"), com o
 * código curto dela e o link: só a organização recebe.
 */
export function TicketSeriesLink({
  base,
  series,
}: {
  base: string;
  series: components["schemas"]["TicketSeries"];
}) {
  const t = useTranslations("Tickets");
  const { code } = useMatchLabels(series.single);
  return (
    <Link href={`${base}/matches/${series.key}`}>
      {t("series", { code: code(series.key) })}
    </Link>
  );
}
