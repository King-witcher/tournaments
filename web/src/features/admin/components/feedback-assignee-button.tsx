"use client";

import { UserFollow } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useRef, useState } from "react";

import { Avatar } from "@/shared/ui/avatar";
import { ConfirmModal } from "@/shared/ui/confirm-modal";
import { IconButton } from "@/shared/ui/icon-button";
import type { OverflowAction } from "@/shared/ui/overflow-actions";
import type { FeedbackTarget } from "../hooks/use-feedback-actions";
import { useFeedbackPerson } from "../hooks/use-feedback-person";

type Props = {
  feedback: FeedbackTarget;
  me?: number;
  /** Assumir ou liberar, do `useFeedbackActions` (com a pergunta, se houver). */
  action: OverflowAction;
  pending?: boolean;
  disabled?: boolean;
};

/**
 * A célula "Com quem está" da lista: o avatar de quem assumiu, como botão que
 * libera (o tooltip diz com quem está; o de outra pessoa pergunta antes, com
 * o nome) ou, sem ninguém, o ícone que assume ali mesmo.
 */
export function FeedbackAssigneeButton({
  feedback: f,
  me,
  action,
  pending,
  disabled,
}: Props) {
  const t = useTranslations("Admin.feedback");
  const person = useFeedbackPerson(me);
  const [asking, setAsking] = useState(false);
  const button = useRef<HTMLButtonElement>(null);
  const holder = f.assignee;

  const label = !holder
    ? action.label
    : holder.user_id === me
      ? t("holderMine")
      : t("holderOther", { name: person(holder) });

  return (
    <>
      <IconButton
        ref={button}
        label={label}
        tooltipPassThrough
        size="sm"
        pending={pending}
        disabled={disabled}
        onClick={() => (action.confirm ? setAsking(true) : action.onSelect?.())}
      >
        {holder ? (
          <Avatar
            src={holder.avatar_url}
            name={holder.display_name}
            size="sm"
          />
        ) : (
          <UserFollow />
        )}
      </IconButton>
      <ConfirmModal
        open={asking}
        onClose={() => {
          setAsking(false);
          requestAnimationFrame(() => button.current?.focus());
        }}
        onConfirm={() => {
          setAsking(false);
          requestAnimationFrame(() => button.current?.focus());
          action.onSelect?.();
        }}
        title={action.label}
        confirmLabel={action.label}
        destructive={false}
      >
        {action.confirm?.question}
      </ConfirmModal>
    </>
  );
}
