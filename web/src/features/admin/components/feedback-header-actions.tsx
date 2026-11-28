"use client";

import { focusIfLost } from "@/shared/lib/focus";
import { ActionWithNote } from "@/shared/ui/action-with-note";
import { Button } from "@/shared/ui/button";
import { ConfirmButton } from "@/shared/ui/confirm-button";
import {
  type FeedbackAction,
  type FeedbackTarget,
  useFeedbackActions,
} from "../hooks/use-feedback-actions";
import { FEEDBACK_TITLE_ID } from "../lib/focus";
import styles from "./feedback-header-actions.module.scss";

type Props = { feedback: FeedbackTarget; me?: number };

/**
 * Os botões do cabeçalho do feedback: assumir ou liberar e resolver ou
 * reabrir, com o próximo passo como primário (sem ninguém, "Assumir";
 * assumido por quem vê, "Marcar como resolvido"; resolvido, nenhum). Liberar
 * o de outra pessoa pede confirmação com o nome dela. O resto fica no ⋯
 * (`FeedbackMenu`). Depois de cada um a página recarrega e o foco vai ao
 * título, porque o botão troca.
 */
export function FeedbackHeaderActions({ feedback: f, me }: Props) {
  const actions = useFeedbackActions({ me });
  const resolved = f.status === "resolved";
  const mine = f.assignee?.user_id === me;
  const assignment = actions.assignment(f);
  const resolution = actions.resolution(f);
  const assignKey: FeedbackAction = f.assignee ? "release" : "assign";
  const resolveKey: FeedbackAction = resolved ? "reopen" : "resolve";

  const run = (action: FeedbackAction) => {
    actions.act(f, action);
    focusIfLost(FEEDBACK_TITLE_ID);
  };

  const assignButton = assignment.confirm ? (
    <ConfirmButton
      key="assignment"
      kind="secondary"
      destructive={false}
      question={assignment.confirm.question}
      onConfirm={() => run(assignKey)}
      {...actions.buttonFor(f.id, assignKey)}
    >
      {assignment.label}
    </ConfirmButton>
  ) : (
    <Button
      key="assignment"
      kind={!resolved && !f.assignee ? "primary" : "secondary"}
      onClick={() => run(assignKey)}
      {...actions.buttonFor(f.id, assignKey)}
    >
      {assignment.label}
    </Button>
  );
  const resolveButton = (
    <Button
      key="resolution"
      kind={!resolved && mine ? "primary" : "secondary"}
      onClick={() => run(resolveKey)}
      {...actions.buttonFor(f.id, resolveKey)}
    >
      {resolution.label}
    </Button>
  );

  return (
    <ActionWithNote error={actions.stateOf(f.id).error}>
      <div className={styles.buttons}>
        {/* O primário vem primeiro. */}
        {mine && !resolved
          ? [resolveButton, assignButton]
          : [assignButton, resolveButton]}
      </div>
    </ActionWithNote>
  );
}
