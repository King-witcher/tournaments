"use client";

import { useTranslations } from "next-intl";
import { type RefObject, useRef, useState } from "react";

import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { Button } from "@/shared/ui/button";
import { FormModal } from "@/shared/ui/form-modal";
import { TextInput } from "@/shared/ui/text-input";
import { Toast } from "@/shared/ui/toast";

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
  /** O email de agora: o botão vira "Trocar email". */
  email?: string | null;
};

/**
 * "Pôr email" ou "Trocar email" na linha da conta: o `FormModal` com o
 * endereço, para onde a API manda o link que grava o email e entra na conta.
 * A conta só muda quando a pessoa abre o link; a lista continua igual, e o
 * toast diz para onde foi.
 */
export function AccountEmailButton({ userId, name, email }: Props) {
  const t = useTranslations("Admin.accounts.email");
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [sentTo, setSentTo] = useState<string>();

  return (
    <>
      <Button
        ref={trigger}
        kind="ghost"
        size="sm"
        onClick={() => {
          setSentTo(undefined);
          setOpen(true);
        }}
      >
        {email ? t("change") : t("add")}
      </Button>
      {open && (
        <EmailModal
          userId={userId}
          name={name}
          email={email}
          trigger={trigger}
          onClose={() => setOpen(false)}
          onSent={(to) => {
            setOpen(false);
            setSentTo(to);
            trigger.current?.focus();
          }}
        />
      )}
      <Toast
        open={sentTo !== undefined}
        onClose={() => setSentTo(undefined)}
        title={t("sent", { email: sentTo ?? "" })}
      />
    </>
  );
}

/** O Modal aberto: um a cada abertura, para começar vazio. */
function EmailModal({
  userId,
  name,
  email,
  trigger,
  onClose,
  onSent,
}: Props & {
  trigger: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
  onSent: (to: string) => void;
}) {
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
      returnFocusTo={trigger}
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
