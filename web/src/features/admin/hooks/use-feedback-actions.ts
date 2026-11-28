"use client";

import { useTranslations } from "next-intl";
import { useState } from "react";

import { useRouter } from "@/i18n/navigation";
import type { ApiResponse } from "@/shared/api/call";
import { api } from "@/shared/api/client";
import type { components } from "@/shared/api/schema";
import { useApiAction } from "@/shared/api/use-api-action";
import type { OverflowAction } from "@/shared/ui/overflow-actions";
import { useFeedbackPerson } from "./use-feedback-person";

type Status = components["schemas"]["FeedbackStatus"];

/** O que as ações precisam saber de um feedback (a linha da lista ou o detalhe). */
export type FeedbackTarget = {
  id: number;
  status: Status;
  assignee?: components["schemas"]["FeedbackPerson"] | null;
};

export type FeedbackAction =
  | "assign"
  | "release"
  | "resolve"
  | "reopen"
  | "markNew"
  | "archive"
  | "unarchive"
  | "delete";

/** O estado que cada troca grava (reabrir e desarquivar voltam a visto). */
const NEXT_STATUS: Partial<Record<FeedbackAction, Status>> = {
  resolve: "resolved",
  reopen: "seen",
  markNew: "new",
  archive: "archived",
  unarchive: "seen",
};

type Options = {
  /** Quem vê: liberar o de outra pessoa pede confirmação com o nome dela. */
  me?: number;
  /** Depois de excluir; sem ele, a página recarrega (a lista). */
  onDeleted?: () => void;
};

/**
 * As ações sobre o feedback, as mesmas na lista (o ⋯ e o clique direito de
 * cada linha, o avatar de quem assumiu) e no detalhe (os botões do cabeçalho
 * e o ⋯): assumir, liberar, resolver, reabrir, marcar como novo, arquivar,
 * desarquivar e excluir. Um `useApiAction` para todas: com uma no ar, as
 * outras esperam. `stateOf(id)` diz se a ação em andamento (ou o erro da
 * última) é daquele feedback; `buttonFor(id, ação)` dá o `pending` e o
 * `disabled` de um botão. Deu certo, a página recarrega; deu errado também
 * (quem assume depois de outra pessoa recebe o nome dela no erro, e a página
 * já mostra quem assumiu).
 */
export function useFeedbackActions({ me, onDeleted }: Options = {}) {
  const t = useTranslations("Admin.feedback.detail");
  const person = useFeedbackPerson(me);
  const router = useRouter();
  const { run, pending, error } = useApiAction();
  const [last, setLast] = useState<{ id: number; action: FeedbackAction }>();

  const request = (
    id: number,
    action: FeedbackAction,
  ): Promise<ApiResponse<unknown>> => {
    const path = { params: { path: { id } } };
    if (action === "assign") {
      return api.POST("/admin/feedback/{id}/assignment", path);
    }
    if (action === "release") {
      return api.DELETE("/admin/feedback/{id}/assignment", path);
    }
    if (action === "delete") return api.DELETE("/admin/feedback/{id}", path);
    const status = NEXT_STATUS[action] ?? "seen";
    return api.PUT("/admin/feedback/{id}/status", {
      ...path,
      body: { status },
    });
  };

  const act = (f: FeedbackTarget, action: FeedbackAction) => {
    if (pending) return;
    setLast({ id: f.id, action });
    run(
      () => request(f.id, action),
      () => (action === "delete" && onDeleted ? onDeleted() : router.refresh()),
      () => router.refresh(),
    );
  };

  const stateOf = (id: number) => {
    const here = last?.id === id;
    return {
      pending: pending && here,
      error: here ? error : undefined,
    };
  };

  const buttonFor = (id: number, action: FeedbackAction) => {
    const running = pending && last?.id === id && last.action === action;
    return { pending: running, disabled: pending && !running };
  };

  /** Assumir ou liberar; o de outra pessoa pergunta antes, com o nome. */
  const assignment = (f: FeedbackTarget): OverflowAction => {
    if (!f.assignee) {
      return { label: t("assign"), onSelect: () => act(f, "assign") };
    }
    const mine = f.assignee.user_id === me;
    return {
      label: t("release"),
      onSelect: () => act(f, "release"),
      confirm: mine
        ? undefined
        : { question: t("releaseQuestion", { name: person(f.assignee) }) },
    };
  };

  /** Marcar como resolvido ou, resolvido, reabrir. */
  const resolution = (f: FeedbackTarget): OverflowAction =>
    f.status === "resolved"
      ? { label: t("reopen"), onSelect: () => act(f, "reopen") }
      : { label: t("resolve"), onSelect: () => act(f, "resolve") };

  /** O resto do ⋯: marcar como novo (do visto), arquivar ou desarquivar, excluir. */
  const others = (f: FeedbackTarget): OverflowAction[] => [
    ...(f.status === "seen"
      ? [{ label: t("markNew"), onSelect: () => act(f, "markNew") }]
      : []),
    f.status === "archived"
      ? { label: t("unarchive"), onSelect: () => act(f, "unarchive") }
      : { label: t("archive"), onSelect: () => act(f, "archive") },
    {
      label: t("delete"),
      destructive: true,
      confirm: { question: t("deleteQuestion") },
      onSelect: () => act(f, "delete"),
    },
  ];

  /** Todas, na ordem do ⋯ e do clique direito de uma linha. */
  const items = (f: FeedbackTarget) => [
    assignment(f),
    resolution(f),
    ...others(f),
  ];

  return {
    act,
    stateOf,
    buttonFor,
    assignment,
    resolution,
    others,
    items,
  };
}
