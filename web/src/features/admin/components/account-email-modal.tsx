"use client";

import { useTranslations } from "next-intl";
import { type RefObject, useState } from "react";

import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { FormModal } from "@/shared/ui/form-modal";
import { TextInput } from "@/shared/ui/text-input";

/** Os códigos que são erro do próprio campo (vão no `invalidText`). */
const FIELD_ERRORS = new Set([
  "email.invalid",
  "email.disposable",
  "auth.email_taken",
  "auth.email_unchanged",
]);

type Props = {
  userId: number;
  name: string;
  /** O email de agora: o título vira "Trocar email". */
  email?: string | null;
  /** Para onde o foco volta ao fechar (o ⋯ da linha). */
  returnFocusTo: RefObject<HTMLElement | null>;
  onClose: () => void;
  onSent: (to: string) => void;
};

/**
 * "Pôr email" ou "Trocar email" de uma conta: o `FormModal` com o endereço,
 * para onde a API manda o link que grava o email e entra na conta. A conta só
 * muda quando a pessoa abre o link. Montado a cada abertura, para começar
 * vazio.
 */
export function AccountEmailModal({
  userId,
  name,
  email,
  returnFocusTo,
  onClose,
  onSent,
}: Props) {
  const t = useTranslations("Admin.accounts.email");
  const { run, pending, error } = useApiAction();
  const { ref, canSubmit } = useFormValidity();
  const [value, setValue] = useState("");
  /** O código do último erro, enquanto o campo não muda. */
  const [failed, setFailed] = useState<string>();
  const fieldError = failed !== undefined && FIELD_ERRORS.has(failed);
  // A mensagem da API fala da conta de quem pede ("sua conta").
  const message = failed === "auth.email_unchanged" ? t("unchanged") : error;

  return (
    <FormModal
      title={email ? t("changeTitle", { name }) : t("addTitle", { name })}
      submitLabel={t("submit")}
      pending={pending}
      submitDisabled={!canSubmit}
      error={fieldError ? undefined : error}
      returnFocusTo={returnFocusTo}
      formRef={ref}
      onClose={onClose}
      onSubmit={() =>
        run(
          () =>
            api.POST("/admin/accounts/{user_id}/email", {
              params: { path: { user_id: userId } },
              body: { email: value },
            }),
          (sent) => onSent(sent.email),
          setFailed,
        )
      }
    >
      <TextInput
        labelText={t("address")}
        helperText={email ? t("current", { email }) : t("help")}
        required
        type="email"
        autoComplete="off"
        value={value}
        onChange={(event) => {
          setValue(event.target.value);
          setFailed(undefined);
        }}
        invalid={fieldError}
        invalidText={fieldError ? message : undefined}
      />
    </FormModal>
  );
}
