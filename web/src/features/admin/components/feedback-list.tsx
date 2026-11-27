import { getLocale, getTranslations } from "next-intl/server";
import { getCurrentUser } from "@/features/auth/server";
import { PendingContent } from "@/features/members/components/pending-content";
import { SearchTransition } from "@/features/members/components/search-transition";
import { redirect } from "@/i18n/navigation";
import { apiErrorMessage } from "@/shared/api/errors";
import { Stack } from "@/shared/ui/carbon/stack";
import { Notice } from "@/shared/ui/notice";
import { TableSkeleton } from "@/shared/ui/skeleton";
import { type FeedbackQuery, feedbackHref } from "../lib/admin-query";
import { getFeedbackPage } from "../server";
import { FeedbackFilterSelect } from "./feedback-filter-select";
import { FeedbackTable } from "./feedback-table";

/**
 * A lista do feedback: o filtro por estado (o padrão, os abertos) e a tabela,
 * do mais novo, 25 por página (da API); a linha abre o detalhe. Fica em
 * `<Suspense>`.
 */
export async function FeedbackList({ query }: { query: FeedbackQuery }) {
  const [loaded, me, t] = await Promise.all([
    getFeedbackPage(query),
    getCurrentUser(),
    getTranslations("Admin"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const page = loaded.data;
  // A página além do fim (endereço antigo) vai para a última.
  if (page.items.length === 0 && page.total > 0) {
    const last = Math.ceil(page.total / page.page_size);
    redirect({
      href: feedbackHref({ ...query, page: last }),
      locale: await getLocale(),
    });
  }
  return (
    <SearchTransition>
      <Stack gap={6}>
        <FeedbackFilterSelect query={query} />
        <PendingContent
          label={t("loading")}
          fallback={<TableSkeleton columns={6} rows={10} />}
        >
          <FeedbackTable page={page} query={query} me={me?.id} />
        </PendingContent>
      </Stack>
    </SearchTransition>
  );
}
