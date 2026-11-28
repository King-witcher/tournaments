import { useTranslations } from "next-intl";

import { useTeamName } from "@/features/teams/hooks/use-team-name";
import type { components } from "@/shared/api/schema";
import { Link } from "@/shared/ui/link";
import { Notice } from "@/shared/ui/notice";

type Props = {
  /** A série da vez de quem vê. */
  series: components["schemas"]["OtherSeries"];
  /** Endereço das séries do torneio, sem a chave. */
  matchesPath: string;
};

/**
 * Round robin: a vez de quem vê é outra série. Esta continua jogável fora de
 * ordem (o "Pronto" fica embaixo); o aviso diz contra quem é a da vez e leva
 * a ela.
 */
export function TurnElsewhereNotice({ series, matchesPath }: Props) {
  const t = useTranslations("Match.veto");
  const tBracket = useTranslations("Bracket");
  const teamName = useTeamName();
  const opponent = series.opponent ? teamName(series.opponent) : "";
  return (
    <Notice
      kind="info"
      title={t("turnElsewhere", { opponent })}
      action={
        <Link href={`${matchesPath}/${series.key}`}>
          {tBracket("pending.open")}
        </Link>
      }
    />
  );
}
