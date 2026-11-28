import type { ReactNode } from "react";

import { ticketHref } from "@/features/tickets/lib/ticket-href";
import { MyTaskNotice } from "@/features/tournaments/components/my-task-notice";
import {
  byUrgency,
  playerTask,
  waitsForViewer,
} from "@/features/tournaments/lib/my-tournaments";
import type { components } from "@/shared/api/schema";
import { ContestedGameNotice } from "../components/contested-game-notice";
import { PendingTiesNotice } from "../components/pending-ties-notice";
import { ShorthandedNotice } from "../components/shorthanded-notice";
import { StageDueNotice } from "../components/stage-due-notice";
import { StartDueNotice } from "../components/start-due-notice";
import { TicketNotice } from "../components/ticket-notice";
import { type Severity, severity, warningsFirst } from "./severity";

type Schemas = components["schemas"];

/**
 * Uma pendência de quem vê, já desenhada: `path` é a página em que ela se
 * resolve (sem o idioma), a mesma das notificações que falam dela, para o
 * sininho contar as duas uma vez só.
 */
export type PendingNotice = {
  kind: Severity;
  key: string;
  path: string;
  node: ReactNode;
};

/**
 * O que só anda se quem vê agir, na ordem da home: as exceções primeiro
 * (`warningsFirst`) e, dentro de cada grupo, o que ele tem de fazer como
 * jogador, do prazo mais curto ao mais longo, e depois o que espera a
 * organização. Serve à home (no servidor) e ao sininho (no cliente).
 * `tenant`: só o desta comunidade. `focusAfter`: o alvo do foco quando o
 * check-in feito no aviso o tira da lista.
 */
export function pendingNotices({
  mine,
  organizing,
  tenant,
  focusAfter,
}: {
  mine?: Schemas["MyTournaments"];
  organizing?: Schemas["Organizing"];
  tenant?: string;
  focusAfter: string;
}): PendingNotice[] {
  const here = (slug: string) => tenant === undefined || slug === tenant;
  const ofHere = <T extends { tournament: { tenant_slug: string } }>(
    items: T[] | undefined,
  ) => (items ?? []).filter((item) => here(item.tournament.tenant_slug));
  const base = (tournament: { tenant_slug: string; slug: string }) =>
    `/${tournament.tenant_slug}/${tournament.slug}`;
  const notice = (
    kind: Severity,
    key: string,
    path: string,
    render: (kind: Severity) => ReactNode,
  ) => ({ kind, key, path, node: render(kind) });

  const tasks = (mine?.registered ?? [])
    .filter((entry) => here(entry.tenant_slug) && waitsForViewer(entry))
    .toSorted(byUrgency);

  return warningsFirst([
    ...tasks.map((entry) => {
      const at = `/${entry.tenant_slug}/${entry.tournament.slug}`;
      const task = playerTask(entry);
      return notice(
        severity(task ?? "check_in"),
        at,
        task && entry.next_match ? `${at}/matches/${entry.next_match.key}` : at,
        (kind) => (
          <MyTaskNotice kind={kind} entry={entry} focusAfter={focusAfter} />
        ),
      );
    }),
    ...ofHere(organizing?.contested).map((item) =>
      notice(
        severity("resolve"),
        `${base(item.tournament)}/${item.key}/${item.game}`,
        `${base(item.tournament)}/matches/${item.key}`,
        (kind) => <ContestedGameNotice kind={kind} item={item} />,
      ),
    ),
    ...ofHere(organizing?.start_due).map((item) =>
      notice(
        severity("start_due"),
        base(item.tournament),
        base(item.tournament),
        (kind) => <StartDueNotice kind={kind} item={item} />,
      ),
    ),
    ...ofHere(organizing?.stage_due).map((item) =>
      notice(
        severity("stage_due"),
        `${base(item.tournament)}/${item.stage}`,
        base(item.tournament),
        (kind) => <StageDueNotice kind={kind} item={item} />,
      ),
    ),
    ...ofHere(organizing?.pending_ties).map((item) =>
      notice(
        severity("pending_ties"),
        `${base(item.tournament)}/ties`,
        `${base(item.tournament)}/standings`,
        (kind) => <PendingTiesNotice kind={kind} item={item} />,
      ),
    ),
    ...ofHere(organizing?.shorthanded).map((item) =>
      notice(
        severity("shorthanded"),
        `${base(item.tournament)}/teams/${item.team}`,
        `${base(item.tournament)}/teams`,
        (kind) => <ShorthandedNotice kind={kind} item={item} />,
      ),
    ),
    ...ofHere(organizing?.tickets).map((item) =>
      notice(
        severity("ticket"),
        `${base(item.tournament)}/tickets/${item.number}`,
        ticketHref(base(item.tournament), item.number),
        (kind) => <TicketNotice kind={kind} item={item} />,
      ),
    ),
  ]);
}
