import { notFound } from "next/navigation";
import { Suspense } from "react";

import { FeedbackDetail } from "@/features/admin/components/feedback-detail";
import { FeedbackDetailSkeleton } from "@/features/admin/components/feedback-detail-skeleton";

/** Um feedback: a mensagem, as imagens, o contexto e o tratamento. */
export default function AdminFeedbackDetailPage({
  params,
}: PageProps<"/[locale]/admin/feedback/[id]">) {
  return (
    <Suspense fallback={<FeedbackDetailSkeleton />}>
      {params.then(({ id }) => {
        if (!/^\d+$/.test(id)) notFound();
        return <FeedbackDetail id={Number(id)} />;
      })}
    </Suspense>
  );
}
