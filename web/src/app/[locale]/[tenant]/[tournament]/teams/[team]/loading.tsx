import { getTranslations } from "next-intl/server";

import { TeamPageSkeleton } from "@/features/teams/components/team-page-skeleton";
import { Page } from "@/shared/ui/page";

/** O time carregando. */
export default async function Loading() {
  const t = await getTranslations("Team.page");
  return (
    <Page width="wide">
      <TeamPageSkeleton label={t("loading")} />
    </Page>
  );
}
