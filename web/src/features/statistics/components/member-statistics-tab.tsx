import { getTranslations } from "next-intl/server";

import { PendingContent } from "@/features/members/components/pending-content";
import { SearchTransition } from "@/features/members/components/search-transition";
import { getMember } from "@/features/members/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { Stack } from "@/shared/ui/carbon/stack";
import { Notice } from "@/shared/ui/notice";
import { getMemberStatistics } from "../server";
import { FocusStatistics } from "./focus-statistics";
import { StatisticsSkeleton } from "./statistics-skeleton";
import { TeamSizeSelect } from "./team-size-select";

type Props = {
  tenant: string;
  /** O `user_id` do endereço, ainda como texto. */
  user: string;
  teamSize: number | undefined;
};

/**
 * A aba Estatísticas da pessoa: a modalidade (com mais de uma) e os mapas e
 * campeões dela em todos os torneios da comunidade, com o que o lado dela
 * escolheu e baniu e o que baniram contra ela. Sem o membro, nada (a casca
 * já mostra o erro). Fica em `<Suspense>`.
 */
export async function MemberStatisticsTab({ tenant, user, teamSize }: Props) {
  const member = await getMember(tenant, user);
  if (!member.ok) return null;
  const userId = member.data.user_id;
  const [loaded, t] = await Promise.all([
    getMemberStatistics(tenant, userId, teamSize),
    getTranslations("Statistics"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const { team_sizes: sizes, team_size: size, statistics } = loaded.data;
  return (
    <SearchTransition>
      <Stack gap={6}>
        {size != null && sizes.length > 1 && (
          <div>
            <TeamSizeSelect
              base={`/${tenant}/members/${userId}/statistics`}
              sizes={sizes}
              value={size}
            />
          </div>
        )}
        <PendingContent
          label={t("loading")}
          fallback={<StatisticsSkeleton focus />}
        >
          <FocusStatistics statistics={statistics} />
        </PendingContent>
      </Stack>
    </SearchTransition>
  );
}
