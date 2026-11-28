"use client";

import { useTranslations } from "next-intl";
import { Fragment } from "react";

import { shownNickname } from "@/features/members/lib/nickname";
import { LocalDayTime } from "@/shared/ui/local-day-time";
import type { ReadyMark } from "../lib/ready-marks";
import styles from "./veto-ready.module.scss";

type Props = {
  marks: ReadyMark[];
  /** Nos times com nomes: quem ficou pronto, um a um; senão, só a hora. */
  byName: boolean;
};

/**
 * Embaixo de um lado no passo "Pronto", em texto de apoio: desde quando ele
 * está pronto ou, nos times, quem já marcou e quando ("Prontos: Fulano hoje
 * às 21h, Ciclano às 21h05"). A hora repete o dia só quando ele muda.
 */
export function ReadyMarks({ marks, byName }: Props) {
  const t = useTranslations("Match.veto");
  const tMember = useTranslations("Member");
  if (marks.length === 0) return null;
  if (!byName) {
    return (
      <p className={styles.detail}>
        {t.rich("readyAt", {
          when: () => <LocalDayTime value={marks[0].at} />,
        })}
      </p>
    );
  }
  return (
    <p className={styles.detail}>
      {t("readyList", { count: marks.length })}{" "}
      {marks.map((mark, i) => (
        <Fragment key={`${mark.actor}:${mark.at}`}>
          {i > 0 && ", "}
          {t.rich("readyBy", {
            name: shownNickname(mark.actor ?? "", tMember("deletedAccount")),
            when: () => (
              <LocalDayTime value={mark.at} sameDayAs={marks[i - 1]?.at} />
            ),
          })}
        </Fragment>
      ))}
    </p>
  );
}
