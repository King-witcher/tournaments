import type { components } from "@/shared/api/schema";
import type { MatchTarget } from "../lib/match-target";
import { CorrectionNote } from "./correction-note";
import { MatchLog } from "./match-log";
import { PendingMatches } from "./pending-matches";

type Schemas = components["schemas"];

type Props = {
  target: MatchTarget;
  detail: Schemas["MatchDetail"];
  /** A chave do torneio, ou `null` se a API falhou. */
  bracket: Schemas["TournamentBracket"] | null;
  names: { a: string; b: string };
};

/**
 * O fim da página da série: o aviso de correção recusada (organização, série
 * decidida), as outras séries que esperam quem vê e, só para a organização,
 * o registro fechado (a série e o veto numa lista só).
 */
export function MatchAfter({ target, detail, bracket, names }: Props) {
  const s = detail.summary;
  const basePath = `/${target.tenant}/${target.slug}/matches`;
  return (
    <>
      {detail.can_manage && s.state === "completed" && bracket && (
        <CorrectionNote
          bracket={bracket}
          matchKey={s.key}
          basePath={basePath}
        />
      )}
      {bracket && (
        // O que mais espera quem vê, para seguir depois de agir nesta.
        <PendingMatches bracket={bracket} basePath={basePath} exclude={s.key} />
      )}
      {detail.can_manage && (
        <MatchLog
          events={detail.history}
          veto={detail.veto ?? null}
          names={names}
        />
      )}
    </>
  );
}
