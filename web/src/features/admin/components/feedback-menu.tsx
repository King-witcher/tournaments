"use client";

import { useRouter } from "@/i18n/navigation";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { OverflowActions } from "@/shared/ui/overflow-actions";
import {
  type FeedbackTarget,
  useFeedbackActions,
} from "../hooks/use-feedback-actions";

/**
 * O ⋯ do detalhe do feedback: o que os botões do cabeçalho não fazem (marcar
 * como novo de novo, arquivar ou desarquivar) e excluir, com a confirmação.
 * Excluído, volta à lista.
 */
export function FeedbackMenu({ feedback }: { feedback: FeedbackTarget }) {
  const router = useRouter();
  const actions = useFeedbackActions({
    onDeleted: () => router.replace("/admin/feedback"),
  });
  const { pending, error } = actions.stateOf(feedback.id);

  return (
    <ActionWithNote error={error} align="end">
      <OverflowActions items={actions.others(feedback)} pending={pending} />
    </ActionWithNote>
  );
}
