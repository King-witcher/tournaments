import { getTranslations } from "next-intl/server";

import { PageHeaderSkeleton, TableSkeleton } from "@/shared/ui/skeleton";

/** A Atividade carregando: o cabeçalho e a tabela. */
export default async function Loading() {
  const t = await getTranslations("Audit");
  return (
    <>
      <PageHeaderSkeleton breadcrumb={false} meta label={t("loading")} />
      <TableSkeleton columns={4} rows={10} />
    </>
  );
}
