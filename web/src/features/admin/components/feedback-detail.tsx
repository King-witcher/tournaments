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
import { getFeedback } from "../server";
import { FeedbackAssignment } from "./feedback-assignment";
import { FeedbackContext } from "./feedback-context";
import { FeedbackImageList } from "./feedback-image-list";
import { FeedbackMenu } from "./feedback-menu";
import { FeedbackNoteForm } from "./feedback-note-form";
import { MarkFeedbackSeen } from "./mark-feedback-seen";

/**
 * O detalhe de um feedback (abrir o novo marca como visto, do navegador): no
 * cabeçalho, o estado,
 * com quem está e quando chegou, "Assumir" ou "Liberar" e, no ⋯, trocar o
 * estado e excluir; a mensagem, as imagens e o contexto na coluna principal
 * e a nota interna na estreita. Fica em `<Suspense>`.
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

  return (
    <>
      <MarkFeedbackSeen id={f.id} isNew={f.status === "new"} />
      <PageHeader
        breadcrumbs={[
          { label: t("sections.feedback"), href: "/admin/feedback" },
        ]}
        title={t("feedback.detail.title", { id: f.id })}
        meta={
          <>
            {`${t(`feedback.status.${f.status}`)} · ${t("feedback.detail.assignedTo", { name: assignee })} · `}
            <LocalDateTime value={f.created_at} />
          </>
        }
        actions={
          <FeedbackAssignment
            id={f.id}
            holder={f.assignee && !mine ? assignee : undefined}
            mine={mine}
          />
        }
        overflow={<FeedbackMenu id={f.id} status={f.status} />}
      />
      <PageColumns
        main={
          <>
            <Panel>
              <Section title={t("feedback.detail.message")}>
                <UserText>{f.message}</UserText>
              </Section>
            </Panel>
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
