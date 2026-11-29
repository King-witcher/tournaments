"use client";

import { Add } from "@carbon/icons-react";
import type { ReactNode } from "react";

import type { ButtonKind } from "@/shared/ui/button";
import { ButtonLink } from "@/shared/ui/button-link";

type Props = {
  /** "Criar sala de veto", "Criar outra sala". */
  children: ReactNode;
  kind?: ButtonKind;
};

/**
 * O link para criar uma sala de veto, com o "+" das ações de criar. De
 * cliente porque o ícone não passa do servidor para o `ButtonLink`.
 */
export function NewVetoRoomLink({ children, kind }: Props) {
  return (
    <ButtonLink href="/veto" kind={kind} renderIcon={Add}>
      {children}
    </ButtonLink>
  );
}
