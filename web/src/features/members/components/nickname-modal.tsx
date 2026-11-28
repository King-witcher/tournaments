"use client";

import { useTranslations } from "next-intl";
import { type RefObject, useState } from "react";

import { useRouter } from "@/i18n/navigation";
import type { ApiResponse } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import { useApiAction } from "@/shared/api/use-api-action";
import { useFormValidity } from "@/shared/hooks/use-form-validity";
import { FormModal } from "@/shared/ui/form-modal";
import { TextInput } from "@/shared/ui/text-input";

/** O mesmo limite da API. */
const MAX_NICKNAME = 32;

/** O código que é erro do próprio campo (vai no `invalidText`, não no rodapé). */
const FIELD_ERROR = "member.nickname_invalid";

type Props = {
  slug: string;
  nickname: string;
  /**
   * O membro de outra pessoa, que só o owner edita (o título leva o
   * apelido dela); sem ele, o próprio apelido.
   */
  userId?: number;
  /** Para onde o foco volta ao fechar (o botão ou o ⋯ que abriu). */
  trigger: RefObject<HTMLElement | null>;
  onClose: () => void;
};

/**
 * O `FormModal` do apelido, montado só aberto (um a cada abertura, para
 * começar com o apelido de agora). Salvo, fecha, a página recarrega com o
 * apelido novo e o foco volta a quem abriu.
 */
export function NicknameModal({
  slug,
  nickname,
  userId,
  trigger,
  onClose,
}: Props) {
  const t = useTranslations("Member");
  const tField = useTranslations("Tenant.nickname");
  const router = useRouter();
  const { run, pending, error } = useApiAction();
  const { ref, canSubmit } = useFormValidity();
  const [value, setValue] = useState(nickname);
  /** O último erro foi do campo, e ele não mudou desde então. */
  const [fieldError, setFieldError] = useState(false);

  // A resposta não importa: a página recarrega.
  const save = (): Promise<ApiResponse<unknown>> =>
    userId === undefined
      ? api.PATCH("/tenants/{slug}/me", {
          params: { path: { slug } },
          body: { nickname: value },
        })
      : api.PUT("/tenants/{slug}/members/{user_id}/nickname", {
          params: { path: { slug, user_id: userId } },
          body: { nickname: value },
        });

  return (
    <FormModal
      title={
        userId === undefined
          ? t("editNickname")
          : t("editNicknameOf", { name: nickname })
      }
      submitLabel={t("nicknameModal.submit")}
      pending={pending}
      submitDisabled={!canSubmit || value.trim() === nickname}
      error={fieldError ? undefined : error}
      returnFocusTo={trigger}
      formRef={ref}
      onClose={onClose}
      onSubmit={() =>
        run(
          save,
          () => {
            onClose();
            router.refresh();
            trigger.current?.focus();
          },
          (code) => setFieldError(code === FIELD_ERROR),
        )
      }
    >
      <TextInput
        labelText={tField("label")}
        required
        maxLength={MAX_NICKNAME}
        autoComplete={userId === undefined ? "nickname" : "off"}
        value={value}
        onChange={(event) => {
          setValue(event.target.value);
          setFieldError(false);
        }}
        invalid={fieldError}
        invalidText={fieldError ? error : undefined}
      />
    </FormModal>
  );
}
