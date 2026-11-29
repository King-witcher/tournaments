"use client";

import { Add } from "@carbon/icons-react";
import { useLocale, useTranslations } from "next-intl";
import { type RefObject, useRef, useState } from "react";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { Button } from "@/shared/ui/button";
import { Stack } from "@/shared/ui/carbon/stack";
import { FormModal } from "@/shared/ui/form-modal";
import { PasswordInput } from "@/shared/ui/password-input";
import { TextInput } from "@/shared/ui/text-input";
import { Toast } from "@/shared/ui/toast";

type Field = "name" | "email" | "password";

/** Os códigos que são erro de um campo (vão no `invalidText` dele). */
const FIELD_OF: Record<string, Field> = {
  "auth.display_name_invalid": "name",
  "email.invalid": "email",
  "auth.email_taken": "email",
  "auth.password_invalid": "password",
};

/**
 * "Criar conta" no topo das Contas: o `FormModal` com nome, email e senha.
 * A conta nasce com o email confirmado e nada é mandado a ele, que pode ser
 * inventado; quem cria entrega a senha à pessoa. Feito, o toast confirma e a
 * lista recarrega com a conta nova no topo.
 */
export function CreateAccountButton() {
  const t = useTranslations("Admin.accounts.create");
  const router = useRouter();
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);
  const [created, setCreated] = useState<string>();

  return (
    <>
      <Button
        ref={trigger}
        renderIcon={Add}
        onClick={() => {
          setCreated(undefined);
          setOpen(true);
        }}
      >
        {t("open")}
      </Button>
      {open && (
        <CreateAccountModal
          trigger={trigger}
          onClose={() => setOpen(false)}
          onCreated={(email) => {
            setOpen(false);
            setCreated(email);
            trigger.current?.focus();
            router.refresh();
          }}
        />
      )}
      <Toast
        open={created !== undefined}
        onClose={() => setCreated(undefined)}
        title={t("created", { email: created ?? "" })}
      />
    </>
  );
}

/** O Modal aberto: um a cada abertura, para começar vazio. */
function CreateAccountModal({
  trigger,
  onClose,
  onCreated,
}: {
  trigger: RefObject<HTMLButtonElement | null>;
  onClose: () => void;
  onCreated: (email: string) => void;
}) {
  const t = useTranslations("Admin.accounts.create");
  const tAuth = useTranslations("Auth");
  const locale = useLocale();
  const { run, pending, error } = useApiAction();
  const { ref, canSubmit } = useFormValidity();
  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  /** O campo do último erro, enquanto nenhum campo muda. */
  const [failed, setFailed] = useState<Field | "other">();
  const invalid = (field: Field) =>
    failed === field ? { invalid: true, invalidText: error } : {};
  const edit = (set: (value: string) => void) => (value: string) => {
    set(value);
    setFailed(undefined);
  };

  return (
    <FormModal
      title={t("title")}
      submitLabel={t("submit")}
      pending={pending}
      submitDisabled={!canSubmit}
      error={failed === "other" ? error : undefined}
      returnFocusTo={trigger}
      formRef={ref}
      onClose={onClose}
      onSubmit={() =>
        run(
          () =>
            api.POST("/admin/accounts", {
              body: { display_name: name, email, password, locale },
            }),
          (account) => onCreated(account.email),
          (code) => setFailed(FIELD_OF[code] ?? "other"),
        )
      }
    >
      <Stack gap={6}>
        <TextInput
          labelText={tAuth("name")}
          required
          autoComplete="off"
          maxLength={32}
          value={name}
          onChange={(e) => edit(setName)(e.target.value)}
          {...invalid("name")}
        />
        <TextInput
          labelText={tAuth("email")}
          helperText={t("emailHelp")}
          required
          type="email"
          autoComplete="off"
          maxLength={254}
          value={email}
          onChange={(e) => edit(setEmail)(e.target.value)}
          {...invalid("email")}
        />
        <PasswordInput
          labelText={tAuth("password")}
          required
          autoComplete="new-password"
          minLength={8}
          maxLength={128}
          value={password}
          onChange={(e) => edit(setPassword)(e.target.value)}
          {...invalid("password")}
        />
        <PasswordInput
          labelText={tAuth("confirmPassword")}
          required
          sameAs={password}
          autoComplete="new-password"
          value={confirm}
          onChange={(e) => edit(setConfirm)(e.target.value)}
        />
      </Stack>
    </FormModal>
  );
}
