import { getTranslations } from "next-intl/server";

import { TabLoading, TableSkeleton } from "@/shared/ui/skeleton";

/** Os chamados carregando: a tabela. */
export default async function Loading() {
  const t = await getTranslations("Tickets");
  return (
    <TabLoading label={t("loading")}>
      <TableSkeleton columns={5} />
    </TabLoading>
  );
}
