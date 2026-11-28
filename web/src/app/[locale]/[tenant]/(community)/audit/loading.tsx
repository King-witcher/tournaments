import { getTranslations } from "next-intl/server";

import { PageHeaderSkeleton, TableSkeleton } from "@/shared/ui/skeleton";

/** A Auditoria da comunidade carregando: o cabeçalho e a tabela. */
export default async function Loading() {
  const t = await getTranslations("Audit");
  return (
    <>
      <PageHeaderSkeleton breadcrumb="belowLg" meta label={t("loading")} />
      <TableSkeleton columns={6} rows={10} />
    </>
  );
}
