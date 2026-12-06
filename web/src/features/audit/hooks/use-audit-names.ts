import { useTranslations } from "next-intl";

import type { AuditNames } from "../lib/audit-names";

/**
 * O nome de agora de quem e do time que um evento cita pelo id, pelos mapas
 * que a página traz: conta excluída, "Conta excluída"; time sem nome, como
 * nas outras telas ("Time de {capitão}"; no duelo, o jogador).
 */
export function useAuditNames(names: AuditNames) {
  const t = useTranslations("Audit");
  const tTeam = useTranslations("Team");

  /** A pessoa `id`; fora do mapa, "nº {id}". */
  function person(id: unknown): string {
    if (typeof id !== "number") return t("values.empty");
    const name = names.people[String(id)];
    if (name === undefined) return t("filters.unknown", { id });
    return name === "" ? t("deletedAccount") : name;
  }

  /** O time `id` como está agora; o que não existe mais, "Time sem nome". */
  function team(id: unknown): string {
    const now = typeof id === "number" ? names.teams[String(id)] : undefined;
    if (!now) return t("unnamedTeam");
    if (now.name) return now.name;
    const captain = now.captain === "" ? t("deletedAccount") : now.captain;
    return now.solo ? captain : tTeam("teamOf", { captain });
  }

  /**
   * O time de uma formação gravada (`stored`: o nome e o capitão de então):
   * com nome, o de agora (ou o de então); sem nome, pelo capitão de então,
   * para a linha não chamar o time por quem só virou capitão depois.
   */
  function teamAt(
    id: unknown,
    stored: { name?: string | null; captain?: number | null },
  ): string {
    const now = typeof id === "number" ? names.teams[String(id)] : undefined;
    if (now?.name) return now.name;
    if (stored.name) return stored.name;
    if (stored.captain != null) {
      return tTeam("teamOf", { captain: person(stored.captain) });
    }
    return team(id);
  }

  return { person, team, teamAt };
}
