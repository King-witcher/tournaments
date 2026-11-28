import { getTranslations } from "next-intl/server";

import { TabLoading, TableSkeleton } from "@/shared/ui/skeleton";

/** A Auditoria do torneio carregando: a tabela. */
export default async function Loading() {
  const t = await getTranslations("Audit");
  return (
    <TabLoading label={t("loading")}>
      <TableSkeleton columns={5} rows={10} />
    </TabLoading>
  );
}
