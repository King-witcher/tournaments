import type { ReactNode } from "react";

import type { components } from "@/shared/api/schema";
import { Link } from "@/shared/ui/link";
import { useTeamName } from "../hooks/use-team-name";
import { teamHref } from "../lib/team-path";

type Props = {
  tenant: string;
  /** Slug do torneio do time. */
  tournament: string;
  team: components["schemas"]["Team"];
  /** No meio de uma frase: sublinhado, sem a altura de toque. */
  inline?: boolean;
  size?: "sm" | "md" | "lg";
  className?: string;
  /** O que vai dentro do link no lugar do nome (ex.: o nome num `span` que corta). */
  children?: (name: string) => ReactNode;
};

/**
 * O nome de um lado da partida (`useTeamName`) como link (`teamHref`): no
 * time de um jogador (o duelo), para a página da pessoa, como o apelido em
 * toda lista, e sem link quando ela saiu da comunidade (a página dela não
 * abre mais); nos times, para a página do time no torneio.
 */
export function TeamName({
  tenant,
  tournament,
  team,
  inline,
  size,
  className,
  children,
}: Props) {
  const name = useTeamName()(team);
  const content = children ? children(name) : name;
  const href = teamHref(tenant, tournament, team);
  if (!href) {
    return <span className={className}>{content}</span>;
  }
  return (
    <Link href={href} inline={inline} size={size} className={className}>
      {content}
    </Link>
  );
}
