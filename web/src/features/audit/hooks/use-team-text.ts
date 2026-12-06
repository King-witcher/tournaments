import { useFormatter, useTranslations } from "next-intl";

import type { AuditNames } from "../lib/audit-names";
import {
  formationDiff,
  formationTeams,
  seedingDiff,
  type TeamDiff,
} from "../lib/formation-diff";
import { useAuditNames } from "./use-audit-names";

type Line = { key: string; text: string };

/**
 * As linhas do detalhe que citam pessoas e times pelo id, com os nomes que a
 * página traz: a formação time a time, a ordem da chave, quem saiu e entrou,
 * quem veio na junção, a capitania que passou sozinha, quem enviou a captura
 * removida e a ordem do desempate.
 */
export function useTeamText(names: AuditNames) {
  const t = useTranslations("Audit.lines");
  const format = useFormatter();
  const { person, team, teamAt } = useAuditNames(names);

  const people = (ids: number[]) =>
    format.list(ids.map(person), { type: "conjunction" });

  function teamDiff(diff: TeamDiff): string {
    const label = teamAt(diff.team.id, diff.team);
    switch (diff.kind) {
      case "created":
        return t("created", {
          names: people(diff.team.members),
          captain: person(diff.team.captain),
        });
      case "removed":
        return t("removed", { team: label });
      case "changed": {
        const parts: string[] = [];
        if (diff.joined.length > 0) {
          const count = diff.joined.length;
          parts.push(t("joined", { count, names: people(diff.joined) }));
        }
        if (diff.left.length > 0) {
          const count = diff.left.length;
          parts.push(t("left", { count, names: people(diff.left) }));
        }
        if (diff.captain !== null) {
          parts.push(t("captain", { name: person(diff.captain) }));
        }
        return t("teamChanged", { team: label, changes: parts.join("; ") });
      }
    }
  }

  /** A formação salva (`changes.teams`), uma linha por time que mudou. */
  function formation(change: Record<string, unknown>): Line[] {
    const diffs = formationDiff(
      formationTeams(change.from),
      formationTeams(change.to),
    );
    return diffs.map((diff, index) => ({
      key: `teams.${index}`,
      text: teamDiff(diff),
    }));
  }

  /** A ordem da chave nova (`changes.team_ids`). */
  function seeding(change: Record<string, unknown>): Line {
    const { partial, seeds } = seedingDiff(change.from, change.to);
    const list = seeds
      .map((seed) =>
        t("seed", { position: seed.position, team: team(seed.team) }),
      )
      .join(", ");
    return {
      key: "team_ids",
      text: t(partial ? "seedingMoved" : "seeding", { list }),
    };
  }

  /** O que `details` cita pelo id. */
  function details(d: Record<string, unknown>, action: string): Line[] {
    const lines: Line[] = [];
    const fromTeam = action.startsWith("team.") ? d.from : undefined;
    if (typeof d.out === "number" && typeof d.in === "number") {
      const out = person(d.out);
      const sub = person(d.in);
      lines.push({
        key: "substitution",
        text:
          typeof fromTeam === "number"
            ? t("substitutedFrom", { out, in: sub, team: team(fromTeam) })
            : t("substituted", { out, in: sub }),
      });
    }
    if (typeof d.player === "number") {
      lines.push({
        key: "player",
        text: t("player", { name: person(d.player) }),
      });
    }
    if (Array.isArray(d.players) && typeof fromTeam === "number") {
      const ids = d.players.filter((p): p is number => typeof p === "number");
      lines.push({
        key: "merged",
        text: t("merged", {
          count: ids.length,
          team: team(fromTeam),
          names: people(ids),
        }),
      });
    }
    const passed = (raw: unknown) => {
      if (raw === null || typeof raw !== "object") return null;
      const { from, to } = raw as Record<string, unknown>;
      return { from: person(from), to: person(to) };
    };
    const captain = passed(d.captain);
    if (captain)
      lines.push({ key: "captain", text: t("captainPassed", captain) });
    const fromCaptain = passed(d.from_captain);
    if (fromCaptain && typeof fromTeam === "number") {
      lines.push({
        key: "from_captain",
        text: t("fromCaptainPassed", { ...fromCaptain, team: team(fromTeam) }),
      });
    }
    if (typeof d.uploaded_by === "number") {
      lines.push({
        key: "uploaded_by",
        text: t("uploadedBy", { name: person(d.uploaded_by) }),
      });
    }
    if (Array.isArray(d.teams)) {
      const list = d.teams
        .map((id, index) => t("seed", { position: index + 1, team: team(id) }))
        .join(", ");
      lines.push({ key: "tie_order", text: t("tieOrder", { list }) });
    }
    return lines;
  }

  return { formation, seeding, details };
}
