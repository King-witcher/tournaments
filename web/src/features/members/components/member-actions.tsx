"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { useRouter } from "@/i18n/navigation";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import { useMenuTrigger } from "@/shared/hooks/use-menu-trigger";
import { focusIfLost } from "@/shared/lib/focus";
import { ErrorText } from "@/shared/ui/error-text";
import {
  type OverflowAction,
  OverflowActions,
} from "@/shared/ui/overflow-actions";
import styles from "./member-actions.module.scss";
import { NicknameModal } from "./nickname-modal";

type Props = {
  slug: string;
  member: Pick<
    components["schemas"]["Member"],
    "user_id" | "nickname" | "role"
  >;
  /** Owner: alterna o membro entre jogador e organizador. */
  canChangeRole: boolean;
  /** Owner: edita o apelido de qualquer membro, o dele também. */
  canEditNickname: boolean;
  /** Owner remove qualquer um; organizador, só jogadores (a API confere de novo). */
  canRemove: boolean;
  /** Para onde vai o foco quando a linha some (o membro foi removido). */
  focusId: string;
};

/**
 * O ⋯ da linha de um membro: editar o apelido (no `NicknameModal`), trocar
 * o papel e remover (com a confirmação do que acontece com ele). O erro
 * aparece junto do ⋯.
 */
export function MemberActions({
  slug,
  member,
  canChangeRole,
  canEditNickname,
  canRemove,
  focusId,
}: Props) {
  const t = useTranslations("Tenant.members");
  const tMember = useTranslations("Member");
  const router = useRouter();
  const { run, pending, error } = useApiAction();
  const { wrapper, trigger } = useMenuTrigger();
  const [editing, setEditing] = useState(false);
  const name = member.nickname;
  const path = { params: { path: { slug, user_id: member.user_id } } };
  const items: OverflowAction[] = [];

  if (canEditNickname) {
    items.push({
      label: tMember("editNickname"),
      onSelect: () => setEditing(true),
    });
  }
  if (canChangeRole && member.role !== "owner") {
    const next = member.role === "player" ? "organizer" : "player";
    items.push({
      label: next === "organizer" ? t("makeOrganizer") : t("makePlayer"),
      onSelect: () =>
        run(
          () =>
            api.PUT("/tenants/{slug}/members/{user_id}/role", {
              ...path,
              body: { role: next },
            }),
          () => router.refresh(),
        ),
    });
  }
  if (canRemove) {
    items.push({
      label: t("remove"),
      destructive: true,
      confirm: {
        title: t("removeTitle", { name }),
        question: t("removeConfirm", { name }),
      },
      onSelect: () =>
        run(
          () => api.DELETE("/tenants/{slug}/members/{user_id}", path),
          () => {
            router.refresh();
            focusIfLost(focusId);
          },
        ),
    });
  }

  return (
    <div ref={wrapper} className={styles.actions}>
      <OverflowActions
        items={items}
        pending={pending}
        size="sm"
        label={t("actions", { name })}
      />
      {editing && (
        <NicknameModal
          slug={slug}
          nickname={member.nickname}
          userId={member.user_id}
          trigger={trigger}
          onClose={() => setEditing(false)}
        />
      )}
      {error && (
        <div className={styles.error}>
          <ErrorText>{error}</ErrorText>
        </div>
      )}
    </div>
  );
}
