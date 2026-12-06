import { useTranslations } from "next-intl";
import { createElement, type ReactNode } from "react";

import { parseUserAgent } from "@/features/auth/lib/user-agent";
import { useMatchLabels } from "@/features/matches/hooks/use-match-labels";
import type { components } from "@/shared/api/schema";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import type { AuditAction } from "../lib/actions";
import { type AuditNames, NO_NAMES } from "../lib/audit-names";
import { type FieldValue, fieldOf, fieldRank } from "../lib/fields";
import { useAuditNames } from "./use-audit-names";
import { useTeamText } from "./use-team-text";

export type AuditEvent = components["schemas"]["AuditEvent"];

/** Um valor de `details` ou `changes`, como chega. */
type Json = unknown;

/** `details` e `changes` como objetos (o schema os declara sem chaves). */
export function detailsOf(event: AuditEvent) {
  return (event.details ?? {}) as Record<string, Json>;
}

export function changesOf(event: AuditEvent) {
  return (event.changes ?? {}) as Record<string, Record<string, Json>>;
}

/** Texto de um detalhe para o `select` do ICU (`other` quando falta). */
function choice(value: Json) {
  if (typeof value === "boolean") return String(value);
  return typeof value === "string" && /^[a-z_]+$/.test(value) ? value : "other";
}

/**
 * Os textos de um evento do registro, no idioma de quem vê: a ação (com o
 * método, o provedor ou o idioma de `details` dentro da frase), o aparelho
 * pelo navegador, e cada mudança de `changes` com o rótulo do campo e os
 * valores traduzidos como nos formulários. `maps`: o nome de cada mapa pelo
 * slug (o que não está lá sai do próprio slug); `names`: o das pessoas e dos
 * times citados pelo id, que a página traz.
 */
export function useAuditText(
  maps: Record<string, string> = {},
  names: AuditNames = NO_NAMES,
) {
  const t = useTranslations("Audit");
  const tForm = useTranslations("TournamentForm");
  const tRoles = useTranslations("Roles");
  const tLocales = useTranslations("Locales");
  const tSessions = useTranslations("Account.sessions");
  const { code } = useMatchLabels(false);
  const { person } = useAuditNames(names);
  const teamText = useTeamText(names);

  /** A ação sem os detalhes (no filtro): o texto geral de cada uma. */
  function actionName(code: AuditAction) {
    return t(`actions.${code}`, {
      method: "other",
      provider: "other",
      all: "other",
      state: "other",
      removed: "other",
      shuffled: "other",
      via: "other",
      confirmed: "other",
      kind: "other",
      destination: "other",
      returned: "other",
      write: "other",
      scope: "tenant",
      locale: "none",
    });
  }

  function action(event: AuditEvent) {
    const details = detailsOf(event);
    const locale = details.locale;
    const params = {
      method: choice(details.method),
      provider: choice(details.provider),
      all: choice(details.all),
      state: choice(details.state),
      removed: choice(details.removed),
      shuffled: choice(details.shuffled),
      via: choice(details.via),
      confirmed: choice(details.confirmed),
      kind: choice(details.kind),
      destination: choice(details.destination),
      returned: choice(details.returned),
      write: choice(details.write),
      scope: event.tournament ? "tournament" : "tenant",
      locale:
        locale === "pt" || locale === "es" || locale === "en"
          ? tLocales(locale)
          : "none",
    };
    // A chave é o próprio código (`actions.account.signed_in`).
    return t(`actions.${event.action}`, params);
  }

  /** Navegador e sistema, ou "Navegador desconhecido". */
  function device(userAgent: string | null | undefined) {
    const { browser, os } = parseUserAgent(userAgent);
    if (browser && os) return tSessions("device", { browser, os });
    return browser ?? os ?? tSessions("unknownDevice");
  }

  /** A série pelo código da chave ("Série C1.2"). */
  function match(key: string) {
    return t("match", { code: code(key) });
  }

  /** O nome do mapa pelo slug (`awoken`), ou o slug com espaços. */
  function mapName(slug: string) {
    return maps[slug] ?? slug.replace(/[-_]+/g, " ");
  }

  /** A série decidida: "2–1", "W.O." ou "—" (sem resultado). */
  function seriesResult(raw: Json) {
    if (raw === null || typeof raw !== "object") return t("values.empty");
    const { winner, score } = raw as { winner?: Json; score?: Json };
    if (Array.isArray(score) && score.length === 2) {
      return t("values.score", { a: String(score[0]), b: String(score[1]) });
    }
    return winner ? t("values.walkover") : t("values.empty");
  }

  function value(kind: FieldValue | undefined, raw: Json): ReactNode {
    // A pessoa pelo id, com o nome que a página traz.
    if (kind === "person") return typeof raw === "number" ? person(raw) : null;
    if (kind === "seriesResult") return seriesResult(raw);
    if (raw === null || raw === undefined || raw === "") {
      return t("values.empty");
    }
    if (typeof raw === "boolean") return t(raw ? "values.yes" : "values.no");
    if (typeof raw === "object") return null;
    const text = String(raw);
    const number = Number(raw);
    switch (kind) {
      case "date":
        return Number.isNaN(Date.parse(text))
          ? text
          : createElement(LocalDateTime, { value: text });
      case "mode":
        return text === "duel" || text === "tdm" ? t(`values.${text}`) : text;
      case "role":
        return text === "owner" || text === "organizer" || text === "player"
          ? tRoles(text)
          : text;
      case "admission":
        return text === "open" || text === "invite_only"
          ? tForm(`admissionOptions.${text}`)
          : text;
      case "teamSize":
        return tForm("teamSizeOption", { size: text });
      case "contest":
        return Number.isFinite(number)
          ? tForm("contestOption", { minutes: number })
          : text;
      case "seconds":
        return t("values.seconds", { seconds: text });
      case "bans":
        return Number.isFinite(number)
          ? tForm("championRules.bansOption", { count: number })
          : text;
      case "mapMode":
        return text === "veto" ||
          text === "vote" ||
          text === "random" ||
          text === "off"
          ? tForm(`veto.mapModes.${text}`)
          : text;
      case "vetoOrder":
        return text === "bans_first" || text === "alternating"
          ? tForm(`veto.orders.${text}`)
          : text;
      case "pickOrder":
        return text === "alternating" || text === "blind" || text === "open"
          ? tForm(`championRules.pickOrderOptions.${text}`)
          : text;
      case "noRepeat":
        return text === "series" || text === "stage" || text === "tournament"
          ? tForm(`championRules.otherGamesOptions.${text}`)
          : text;
      case "noRepeatWho":
        return text === "player" || text === "team"
          ? tForm(`championRules.whoOptions.${text}`)
          : text;
      case "teamActor":
        return text === "captain" || text === "anyone"
          ? tForm(`teamRules.actor.${text}`)
          : text;
      case "locale":
        return text === "pt" || text === "es" || text === "en"
          ? tLocales(text)
          : text;
      case "map":
        return mapName(text);
      case "teamPicker":
        return text === "captain" || text === "each_player"
          ? tForm(`teamRules.picker.${text}`)
          : text;
      default:
        return text;
    }
  }

  /**
   * Cada campo que mudou, numa linha: "Início: 20:00 → 21:00". A formação
   * dos times sai time a time e a ordem da chave com os nomes
   * (`useTeamText`). Sem os valores (texto longo, imagem) ou com valor que é
   * lista ou objeto (as fases, o pool), só "alterado".
   */
  function changes(event: AuditEvent): { key: string; text: ReactNode }[] {
    const entries = Object.entries(changesOf(event)).toSorted(
      ([a], [b]) => fieldRank(a) - fieldRank(b),
    );
    return entries.flatMap(([path, change]) => {
      const field = fieldOf(path);
      const label = t(`fields.${field.label}`);
      const hasValues =
        change !== null &&
        typeof change === "object" &&
        ("from" in change || "to" in change);
      if (hasValues && path === "teams") {
        const lines = teamText.formation(change);
        if (lines.length > 0) return lines;
      }
      if (hasValues && path === "team_ids") return [teamText.seeding(change)];
      const from = hasValues ? value(field.value, change.from) : null;
      const to = hasValues ? value(field.value, change.to) : null;
      if (from === null || to === null) {
        return [{ key: path, text: t("changed", { field: label }) }];
      }
      return [
        {
          key: path,
          text: t.rich("change", {
            field: label,
            from: () => from,
            to: () => to,
          }),
        },
      ];
    });
  }

  /**
   * O que `details` tem além do que a frase da ação e as colunas já dizem: o
   * ajuste de rating (pontos e motivo), o motivo do desempate, a nota da
   * organização na série, a partida e o resultado dela, a contestação
   * resolvida, quantos times o sorteio formou, a data da exclusão e, quando
   * há alvo, a fase (sem alvo, ela é o alvo). Antes de tudo, o que cita
   * pessoas e times pelo id (`useTeamText`), com os nomes de agora.
   */
  function details(event: AuditEvent): { key: string; text: ReactNode }[] {
    const d = detailsOf(event);
    const lines: { key: string; text: ReactNode }[] = teamText.details(
      d,
      event.action,
    );
    const delta = Number(d.delta);
    if (d.delta !== undefined && Number.isFinite(delta)) {
      lines.push({
        key: "delta",
        text: t("details.delta", {
          value: delta > 0 ? `+${delta}` : String(delta),
        }),
      });
    }
    if (typeof d.reason === "string" && d.reason !== "") {
      lines.push({
        key: "reason",
        text: t("details.reason", { value: d.reason }),
      });
    }
    if (typeof d.game === "number") {
      lines.push({ key: "game", text: t("details.game", { value: d.game }) });
    }
    const result = d.result as Record<string, Json> | null | undefined;
    if (result && typeof result === "object" && !Array.isArray(result)) {
      lines.push({
        key: "result",
        text: t("details.result", {
          map:
            typeof result.map === "string"
              ? mapName(result.map)
              : t("values.empty"),
          a: String(result.a_frags ?? t("values.empty")),
          b: String(result.b_frags ?? t("values.empty")),
        }),
      });
    }
    if (d.contested === true) {
      lines.push({ key: "contested", text: t("details.contested") });
    }
    if (typeof d.teams === "number") {
      lines.push({
        key: "teams",
        text: t("details.teams", { value: d.teams }),
      });
    }
    if (typeof d.stage === "number" && event.target) {
      lines.push({
        key: "stage",
        text: t("details.stage", { value: d.stage }),
      });
    }
    // A data da exclusão: da comunidade (`deletes_at`) e da conta
    // (`scheduled_for`).
    const due = d.deletes_at ?? d.scheduled_for;
    if (typeof due === "string" && !Number.isNaN(Date.parse(due))) {
      const at = due;
      lines.push({
        key: "deletes_at",
        text: t.rich("details.deletesAt", {
          date: () => createElement(LocalDateTime, { value: at }),
        }),
      });
    }
    if (typeof d.comment === "string" && d.comment !== "") {
      lines.push({
        key: "comment",
        text: t("details.comment", { value: d.comment }),
      });
    }
    return lines;
  }

  return { action, actionName, device, match, changes, details };
}
