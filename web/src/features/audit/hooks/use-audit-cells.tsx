import { useTranslations } from "next-intl";
import type { ReactNode } from "react";

import { memberPath } from "@/features/members/lib/paths";
import { Link } from "@/shared/ui/link";
import { type AuditNames, NO_NAMES } from "../lib/audit-names";
import { type AuditQuery, auditHref } from "../lib/audit-query";
import { type AuditSource, sourceTenant } from "../lib/fetch-page";
import { useAuditNames } from "./use-audit-names";
import { type AuditEvent, detailsOf, useAuditText } from "./use-audit-text";

type Person = { user_id: number; name: string };

/**
 * As células de quem agiu, do alvo, do torneio e da comunidade de um evento.
 * Na comunidade, a pessoa leva à página dela e o torneio e a série, às
 * deles, enquanto existem (o que saiu fica no nome do momento). Na
 * administração, cujas páginas da comunidade o superadmin de fora não abre,
 * cada um filtra o registro por ele. Conta excluída: "Conta excluída", sem
 * link.
 */
export function useAuditCells(
  source: AuditSource,
  base: string,
  query: AuditQuery,
  auditNames: AuditNames = NO_NAMES,
) {
  const t = useTranslations("Audit");
  const text = useAuditText();
  const names = useAuditNames(auditNames);
  const filter = (change: AuditQuery) =>
    auditHref(base, { ...query, ...change });
  // Na comunidade e no torneio, os links levam às páginas dela.
  const community = sourceTenant(source);

  function person({ user_id, name }: Person): ReactNode {
    if (name === "") return t("deletedAccount");
    if (community) {
      return <Link href={memberPath(community, user_id)}>{name}</Link>;
    }
    if (source.scope === "admin") {
      return <Link href={filter({ person: user_id })}>{name}</Link>;
    }
    return name;
  }

  /**
   * Quem agiu; feito por um superadmin personificando a conta, "Root como
   * Ana" na administração e "Administração como Ana" nos outros registros,
   * que não recebem o nome dele.
   */
  function actor(event: AuditEvent): ReactNode {
    if (event.origin === "system") return t("system");
    if (!event.actor) return t("unknownActor");
    const who = person(event.actor);
    if (!event.impersonated) return who;
    const impersonator = event.impersonator;
    return impersonator
      ? t.rich("impersonatedBy", {
          admin: () => person(impersonator),
          actor: () => who,
        })
      : t.rich("impersonatedByAdmin", { actor: () => who });
  }

  function tournament(event: AuditEvent): ReactNode {
    const scope = event.tournament;
    if (!scope) return null;
    if (community && scope.slug) {
      return <Link href={`/${community}/${scope.slug}`}>{scope.label}</Link>;
    }
    if (source.scope === "admin" && scope.id != null) {
      return (
        <Link href={filter({ tournamentId: scope.id })}>{scope.label}</Link>
      );
    }
    return scope.label;
  }

  function tenant(event: AuditEvent): ReactNode {
    const scope = event.tenant;
    if (!scope) return null;
    if (source.scope === "admin" && scope.id != null) {
      return (
        <Link href={filter({ tenant: undefined, tenantId: scope.id })}>
          {scope.label}
        </Link>
      );
    }
    return scope.label;
  }

  /**
   * O alvo; o torneio que é o próprio alvo fica nesta coluna, não na dele.
   * Sem alvo, a fase de `details.stage` (os eventos da fase); o time sem
   * nome (`#id`), pelo nome de agora ("Time de {capitão}"; "Time sem nome"
   * se ele não existe mais).
   */
  function target(event: AuditEvent): ReactNode {
    const target = event.target;
    if (!target) {
      const stage = detailsOf(event).stage;
      return typeof stage === "number" ? t("stage", { number: stage }) : null;
    }
    switch (target.type) {
      case "user":
        return target.id != null
          ? person({ user_id: target.id, name: target.name ?? "" })
          : t("deletedAccount");
      case "tournament":
        return tournament(event) ?? target.label;
      case "tenant":
        return tenant(event) ?? target.label;
      case "match": {
        const key = String(detailsOf(event).match_key ?? target.label ?? "");
        if (key === "") return null;
        const label = text.match(key);
        const slug = event.tournament?.slug;
        return community && slug ? (
          <Link href={`/${community}/${slug}/matches/${key}`}>{label}</Link>
        ) : (
          label
        );
      }
      case "team":
        // O nome do momento; sem nome, o de agora ("Time de {capitão}").
        return !target.label || /^#\d+$/.test(target.label)
          ? names.team(target.id)
          : target.label;
      default:
        return target.label;
    }
  }

  /** O torneio na coluna dele, quando o alvo não é ele mesmo. */
  function tournamentColumn(event: AuditEvent): ReactNode {
    return event.target?.type === "tournament" ? null : tournament(event);
  }

  /** A comunidade na coluna dela, quando o alvo não é ela mesma. */
  function tenantColumn(event: AuditEvent): ReactNode {
    return event.target?.type === "tenant" ? null : tenant(event);
  }

  return { actor, target, tournament: tournamentColumn, tenant: tenantColumn };
}
