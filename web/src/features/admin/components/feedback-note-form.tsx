"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { Form } from "@/shared/ui/carbon/form";
import { Stack } from "@/shared/ui/carbon/stack";
import { FormActions } from "@/shared/ui/form-actions";
import { FormError } from "@/shared/ui/form-error";
import { Notice } from "@/shared/ui/notice";
import { TextArea } from "@/shared/ui/text-area";

/** Caracteres da nota (o mesmo limite da API). */
const MAX_NOTE = 5000;

type Props = { id: number; note: string };

/**
 * A nota interna de quem trata, com o próprio "Salvar nota" (travado sem
 * mudança). Vazia tira a nota. Salva, o aviso de sucesso fica até a próxima
 * mudança.
 */
export function FeedbackNoteForm({ id, note }: Props) {
  const t = useTranslations("Admin.feedback.detail");
  const { run, pending, error } = useApiAction();
  const [value, setValue] = useState(note);
  const [saved, setSaved] = useState(note);
  const [done, setDone] = useState(false);

  return (
    <Form
      onSubmit={(event) => {
        event.preventDefault();
        run(
          () =>
            api.PUT("/admin/feedback/{id}/note", {
              params: { path: { id } },
              body: { note: value },
            }),
          () => {
            setSaved(value.trim());
            setValue(value.trim());
            setDone(true);
          },
        );
      }}
    >
      <Stack gap={6}>
        <TextArea
          labelText={t("note")}
          hideLabel
          rows={6}
          maxLength={MAX_NOTE}
          value={value}
          onChange={(event) => {
            setValue(event.target.value);
            setDone(false);
          }}
        />
        {done && <Notice kind="success">{t("noteSaved")}</Notice>}
        {error && <FormError>{error}</FormError>}
        <FormActions
          submitLabel={t("saveNote")}
          pending={pending}
          disabled={value.trim() === saved}
        />
      </Stack>
    </Form>
  );
}
