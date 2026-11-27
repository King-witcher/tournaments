"use client";

import { useTranslations } from "next-intl";
import { type RefObject, useState } from "react";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { Stack } from "@/shared/ui/carbon/stack";
import { FormModal } from "@/shared/ui/form-modal";
import { TextArea } from "@/shared/ui/text-area";
import { TextInput } from "@/shared/ui/text-input";
import { useTicketImages } from "../hooks/use-ticket-images";
import { useTicketSettings } from "../hooks/use-ticket-settings";
import { ticketHref } from "../lib/ticket-href";
import styles from "./new-ticket-modal.module.scss";
import { TicketImagesField } from "./ticket-images-field";

/** Os mesmos limites da API (`ticket.title_invalid`, `ticket.body_invalid`). */
const MAX_TITLE = 120;
const MAX_BODY = 4000;

export type TicketSeriesTarget = {
  /** A partida (`wb-1-1`), que vai com o chamado. */
  key: string;
  /** O código curto (C1.1), que o Modal mostra. */
  code: string;
};

type Props = {
  tenant: string;
  tournament: string;
  /** O nome do Modal: o do botão que abriu. */
  title: string;
  /** Aberto pelo "Relatar problema" da série. */
  series?: TicketSeriesTarget;
  returnFocusTo?: RefObject<HTMLElement | null>;
  onClose: () => void;
};

/**
 * Abrir chamado: título, descrição e imagens (anexar ou colar com Ctrl+V, em
 * qualquer campo). Pelo "Relatar problema" da série, a série vai junto e
 * aparece em cima. Aberto, leva à página do chamado. O erro do título e da
 * descrição vai no campo; o resto, acima dos botões.
 */
export function NewTicketModal({
  tenant,
  tournament,
  title,
  series,
  returnFocusTo,
  onClose,
}: Props) {
  const t = useTranslations("Tickets");
  const router = useRouter();
  const settings = useTicketSettings();
  const images = useTicketImages({
    tenant,
    tournament,
    max: settings?.max_images ?? 0,
    maxBytes: settings?.max_bytes ?? 0,
  });
  const { run, pending, error } = useApiAction();
  const { ref, canSubmit } = useFormValidity();
  const [subject, setSubject] = useState("");
  const [body, setBody] = useState("");
  const [field, setField] = useState<"title" | "body">();

  const submit = () =>
    run(
      () =>
        api.POST("/tenants/{slug}/tournaments/{tournament}/tickets", {
          params: { path: { slug: tenant, tournament } },
          body: {
            title: subject,
            body,
            images: images.ids,
            match: series?.key ?? null,
          },
        }),
      ({ number }) =>
        router.push(ticketHref(`/${tenant}/${tournament}`, number)),
      (code) =>
        setField(
          code === "ticket.title_invalid"
            ? "title"
            : code === "ticket.body_invalid"
              ? "body"
              : undefined,
        ),
    );

  return (
    <FormModal
      title={title}
      submitLabel={t("open")}
      size="md"
      pending={pending}
      submitDisabled={!canSubmit || images.uploading}
      error={field ? undefined : error}
      formRef={ref}
      returnFocusTo={returnFocusTo}
      onClose={onClose}
      onSubmit={submit}
    >
      {/* Colar uma imagem em qualquer campo a anexa. */}
      <div onPaste={settings?.images ? images.onPaste : undefined}>
        <Stack gap={5}>
          {series && (
            <p className={styles.series}>
              {t("form.series", { code: series.code })}
            </p>
          )}
          <TextInput
            labelText={t("form.title")}
            value={subject}
            required
            maxLength={MAX_TITLE}
            onChange={(event) => setSubject(event.target.value)}
            invalid={field === "title" && error !== undefined}
            invalidText={field === "title" ? error : undefined}
          />
          <TextArea
            labelText={t("form.body")}
            value={body}
            required
            rows={5}
            maxLength={MAX_BODY}
            onChange={(event) => setBody(event.target.value)}
            invalid={field === "body" && error !== undefined}
            invalidText={field === "body" ? error : undefined}
          />
          {settings?.images && <TicketImagesField images={images} />}
        </Stack>
      </div>
    </FormModal>
  );
}
