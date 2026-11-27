"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { Form } from "@/shared/ui/carbon/form";
import { Stack } from "@/shared/ui/carbon/stack";
import { FormActions } from "@/shared/ui/form-actions";
import { FormError } from "@/shared/ui/form-error";
import { Panel } from "@/shared/ui/panel";
import { TextArea } from "@/shared/ui/text-area";
import { useTicketImages } from "../hooks/use-ticket-images";
import { TICKET_REPLY_ID } from "../lib/focus";
import { TicketImagesField } from "./ticket-images-field";

/** O mesmo limite da API (`ticket.body_invalid`). */
const MAX_BODY = 4000;

type Props = {
  tenant: string;
  tournament: string;
  number: number;
  /** As imagens que a API aceita; `null` sem o bucket (sem o campo). */
  images: { max: number; maxBytes: number } | null;
};

/**
 * A resposta no chamado aberto: o texto e as imagens (anexar ou colar com
 * Ctrl+V no campo), com "Enviar". Enviada, o campo esvazia, a página
 * recarrega com a mensagem na conversa e o foco fica no campo.
 */
export function TicketReplyForm({ tenant, tournament, number, images }: Props) {
  const t = useTranslations("Tickets.reply");
  const router = useRouter();
  const picked = useTicketImages({
    tenant,
    tournament,
    max: images?.max ?? 0,
    maxBytes: images?.maxBytes ?? 0,
  });
  const { run, pending, error } = useApiAction();
  const { ref, canSubmit } = useFormValidity();
  const [body, setBody] = useState("");
  const [onField, setOnField] = useState(false);

  const submit = () =>
    run(
      () =>
        api.POST(
          "/tenants/{slug}/tournaments/{tournament}/tickets/{ticket}/messages",
          {
            params: { path: { slug: tenant, tournament, ticket: number } },
            body: { body, images: picked.ids },
          },
        ),
      () => {
        setBody("");
        picked.clear();
        router.refresh();
        document.getElementById(TICKET_REPLY_ID)?.focus();
      },
      (code) => {
        setOnField(code === "ticket.body_invalid");
        // Fechado por outra pessoa: a página mostra.
        if (code === "ticket.closed") router.refresh();
      },
    );

  return (
    <Panel>
      <Form
        ref={ref}
        onSubmit={(event) => {
          event.preventDefault();
          if (!pending && canSubmit && !picked.uploading) submit();
        }}
      >
        <div onPaste={images ? picked.onPaste : undefined}>
          <Stack gap={5}>
            <TextArea
              id={TICKET_REPLY_ID}
              labelText={t("label")}
              value={body}
              required
              rows={4}
              maxLength={MAX_BODY}
              onChange={(event) => setBody(event.target.value)}
              invalid={onField && error !== undefined}
              invalidText={onField ? error : undefined}
            />
            {images && <TicketImagesField images={picked} />}
            {error && !onField && <FormError>{error}</FormError>}
            <FormActions
              submitLabel={t("submit")}
              pending={pending}
              disabled={!canSubmit || picked.uploading}
            />
          </Stack>
        </div>
      </Form>
    </Panel>
  );
}
