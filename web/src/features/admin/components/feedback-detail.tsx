import { getTranslations } from "next-intl/server";

import { getCurrentUser } from "@/features/auth/server";
import { apiErrorMessage } from "@/shared/api/errors";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { Notice } from "@/shared/ui/notice";
import { PageColumns } from "@/shared/ui/page-columns";
import { PageHeader } from "@/shared/ui/page-header";
import { Panel } from "@/shared/ui/panel";
import { Section } from "@/shared/ui/section";
import { UserText } from "@/shared/ui/user-text";
import { FEEDBACK_TITLE_ID } from "../lib/focus";
import { getFeedback } from "../server";
import { FeedbackContext } from "./feedback-context";
import { FeedbackHeaderActions } from "./feedback-header-actions";
import { FeedbackImageList } from "./feedback-image-list";
import { FeedbackMenu } from "./feedback-menu";
import { FeedbackNoteForm } from "./feedback-note-form";
import { MarkFeedbackSeen } from "./mark-feedback-seen";

/**
 * O detalhe de um feedback (abrir o novo marca como visto, do navegador): o
 * título é o da página; no cabeçalho, o estado, com quem está e quando
 * chegou, assumir ou liberar e resolver ou reabrir e, no ⋯, o resto das
 * trocas de estado e excluir; a mensagem (quando há), as imagens e o
 * contexto na coluna principal e a nota interna na estreita. Fica em
 * `<Suspense>`.
 */
export async function FeedbackDetail({ id }: { id: number }) {
  const [loaded, me, t] = await Promise.all([
    getFeedback(id),
    getCurrentUser(),
    getTranslations("Admin"),
  ]);
  if (!loaded.ok) {
    return <Notice kind="error">{await apiErrorMessage(loaded.code)}</Notice>;
  }
  const f = loaded.data;
  const mine = f.assignee?.user_id === me?.id;
  const assignee = !f.assignee
    ? t("feedback.nobody")
    : mine
      ? t("feedback.you")
      : f.assignee.display_name || t("deletedAccount");
  const target = { id: f.id, status: f.status, assignee: f.assignee };

  return (
    <>
      <MarkFeedbackSeen id={f.id} isNew={f.status === "new"} />
      <PageHeader
        breadcrumbs={[
          { label: t("sections.feedback"), href: "/admin/feedback" },
        ]}
        title={
          <span id={FEEDBACK_TITLE_ID} tabIndex={-1}>
            {f.title}
          </span>
        }
        meta={
          <>
            {`${t(`feedback.status.${f.status}`)} · ${t("feedback.detail.assignedTo", { name: assignee })} · `}
            <LocalDateTime value={f.created_at} />
          </>
        }
        actions={<FeedbackHeaderActions feedback={target} me={me?.id} />}
        overflow={<FeedbackMenu feedback={target} />}
      />
      <PageColumns
        main={
          <>
            {f.message && (
              <Panel>
                <Section title={t("feedback.detail.message")}>
                  <UserText>{f.message}</UserText>
                </Section>
              </Panel>
            )}
            {f.image_count > 0 && (
              <Section title={t("feedback.detail.images")}>
                <FeedbackImageList images={f.images} count={f.image_count} />
              </Section>
            )}
            <Panel>
              <Section title={t("feedback.detail.context")}>
                <FeedbackContext feedback={f} />
              </Section>
            </Panel>
          </>
        }
        aside={
          <Panel>
            <Section title={t("feedback.detail.note")}>
              <FeedbackNoteForm id={f.id} note={f.note ?? ""} />
            </Section>
          </Panel>
        }
      />
    </>
  );
}
