import { getTranslations } from "next-intl/server";
import { Suspense } from "react";

import { FeedbackList } from "@/features/admin/components/feedback-list";
import { parseFeedbackQuery } from "@/features/admin/lib/admin-query";
import { PageHeader } from "@/shared/ui/page-header";
import { TableSkeleton } from "@/shared/ui/skeleton";

/** O feedback recebido, com o filtro por estado e as páginas no endereço. */
export default async function AdminFeedbackPage({
  searchParams,
}: PageProps<"/[locale]/admin/feedback">) {
  const t = await getTranslations("Admin");
  return (
    <>
      <PageHeader inSideNav title={t("sections.feedback")} />
      <Suspense fallback={<TableSkeleton columns={6} rows={10} />}>
        {searchParams.then((search) => (
          <FeedbackList query={parseFeedbackQuery(search)} />
        ))}
      </Suspense>
    </>
  );
}
