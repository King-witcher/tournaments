import { getTranslations } from "next-intl/server";

import { getMember } from "@/features/members/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { Notice } from "@/shared/ui/notice";
import { labelFields, modalityField } from "../lib/filter-fields";
import type { StatisticsQuery } from "../lib/params";
import { getMemberStatistics } from "../server";
import { StatisticsPage } from "./statistics-page";

type Props = {
  tenant: string;
  /** O `user_id` do endereço, ainda como texto. */
  user: string;
  /** A modalidade, o mapa e o campeão do endereço. */
  query: StatisticsQuery;
};

/**
 * A aba Estatísticas da pessoa: a mesma tela da comunidade com ela fixa (sem
 * o campo Jogador e sem os líderes), com a modalidade, o mapa e o campeão.
 * Sem o membro, nada (a casca já mostra o erro). Fica em `<Suspense>`.
 */
export async function MemberStatisticsTab({ tenant, user, query }: Props) {
  const member = await getMember(tenant, user);
  if (!member.ok) return null;
  const userId = member.data.user_id;
  const [loaded, t] = await Promise.all([
    getMemberStatistics(tenant, userId, query),
    getTranslations("Statistics"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const { options, filters, statistics } = loaded.data;
  return (
    <StatisticsPage
      base={`/${tenant}/members/${userId}/statistics`}
      query={{
        team_size: filters.team_size ?? undefined,
        map: filters.map ?? undefined,
        champion: filters.champion ?? undefined,
      }}
      fields={[
        ...modalityField(options.team_sizes, t),
        ...labelFields(options, t),
      ]}
      statistics={statistics}
      scope={{
        tenant,
        showTournament: true,
        focus: true,
        map: filters.map ?? undefined,
        champion: filters.champion ?? undefined,
      }}
    />
  );
}
