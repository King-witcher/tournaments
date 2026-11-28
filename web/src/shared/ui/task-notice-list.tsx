import { Children, isValidElement, type ReactNode } from "react";
import noticeStyles from "./task-notice.module.scss";
import styles from "./task-notice-list.module.scss";

/**
 * Tarefas seguidas (`TaskNotice`), uma por linha, numa região nomeada para o
 * leitor de tela: sem título visível, porque cada aviso já diz o que falta.
 * `stacked`: numa coluna estreita (o painel do cabeçalho), cada aviso cabe na
 * largura dela (sem os 288px mínimos do Carbon) e o botão fica embaixo do
 * texto também no computador.
 */
export function TaskNoticeList({
  label,
  stacked,
  children,
}: {
  /** Nome da região para o leitor de tela. */
  label: string;
  stacked?: boolean;
  children: ReactNode;
}) {
  return (
    <section aria-label={label}>
      <ul
        className={
          stacked ? `${styles.list} ${noticeStyles.stacked}` : styles.list
        }
      >
        {Children.toArray(children)
          .filter(isValidElement)
          .map((child) => (
            <li key={child.key}>{child}</li>
          ))}
      </ul>
    </section>
  );
}
