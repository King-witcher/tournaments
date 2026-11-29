"use client";

import { Edit } from "@carbon/icons-react";
import { useTranslations } from "next-intl";
import { useRef, useState } from "react";

import { Button } from "@/shared/ui/button";
import { NicknameModal } from "./nickname-modal";

type Props = {
  slug: string;
  nickname: string;
  /** Outra pessoa, na página dela vista pelo owner; sem ele, o próprio. */
  userId?: number;
};

/**
 * "Editar apelido", no cabeçalho da página da pessoa na comunidade (a
 * própria, ou a de qualquer membro para o owner): abre o `NicknameModal`.
 */
export function EditNicknameButton({ slug, nickname, userId }: Props) {
  const t = useTranslations("Member");
  const trigger = useRef<HTMLButtonElement>(null);
  const [open, setOpen] = useState(false);

  return (
    <>
      <Button
        ref={trigger}
        kind="tertiary"
        renderIcon={Edit}
        onClick={() => setOpen(true)}
      >
        {t("editNickname")}
      </Button>
      {open && (
        <NicknameModal
          slug={slug}
          nickname={nickname}
          userId={userId}
          trigger={trigger}
          onClose={() => setOpen(false)}
        />
      )}
    </>
  );
}
