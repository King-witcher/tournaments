"use client";

import { useTranslations } from "next-intl";

type Person = { user_id: number; display_name: string } | null | undefined;

/**
 * O nome de uma pessoa no feedback: "Você" para quem vê, "Conta excluída"
 * para o marcador (nome vazio) e para o autor que a conta excluída tirou.
 */
export function useFeedbackPerson(me?: number) {
  const t = useTranslations("Admin");
  return (person: Person) => {
    if (!person || person.display_name === "") return t("deletedAccount");
    if (person.user_id === me) return t("feedback.you");
    return person.display_name;
  };
}
