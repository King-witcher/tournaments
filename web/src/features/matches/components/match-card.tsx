import { useTranslations } from "next-intl";
import { TeamName } from "@/features/teams/components/team-name";
import { useTeamName } from "@/features/teams/hooks/use-team-name";
import { placementPlace } from "@/features/tournaments/lib/format";
import type { components } from "@/shared/api/schema";
import { cn } from "@/shared/lib/cn";
import { Link } from "@/shared/ui/link";
import { useMatchLabels } from "../hooks/use-match-labels";
import { isActionable, matchProgress } from "../lib/status";
import styles from "./match-card.module.scss";
import { MatchCardSide } from "./match-card-side";
import { MatchCardStatus } from "./match-card-status";
import { MatchProgressIcon } from "./match-progress-icon";

type Schemas = components["schemas"];

type Props = {
  tenant: string;
  /** Slug do torneio: os nomes dos times levam à página deles. */
  tournament: string;
  match: Schemas["BracketMatch"];
  single: boolean;
  /** Os times da chave, pelo id. */
  entrants: Map<number, Schemas["Team"]>;
  href: string;
};

/**
 * Os placares de cada lado no cartão: o da série decidida ou, enquanto ela
 * corre, os mapas confirmados de cada um.
 */
function scores(
  m: Schemas["BracketMatch"],
  walkover: string,
): [string | null, string | null] {
  const r = m.result;
  if (r?.walkover) return r.winner === "a" ? [walkover, "–"] : ["–", walkover];
  if (r) return [String(r.a_wins), String(r.b_wins)];
  const played = m.a_maps + m.b_maps + m.pending_maps + m.contested_maps > 0;
  if (m.state === "ready" && played)
    return [String(m.a_maps), String(m.b_maps)];
  return [null, null];
}

/**
 * Uma partida na chave: o ícone do estado e o código (o link da partida, que
 * cobre o cartão inteiro), os dois lados (seed, apelido como link para a
 * pessoa, placar) e o que ela espera de quem vê. As de quem vê têm a borda na
 * cor de interação; as que pedem ação, também a faixa à esquerda. A concluída
 * fica sem preenchimento, para o olho achar o que falta jogar. Bye e reset que
 * não precisou ficam discretos, sem link.
 */
export function MatchCard({
  tenant,
  tournament,
  match: m,
  single,
  entrants,
  href,
}: Props) {
  const t = useTranslations("Bracket");
  const { shortCode: code, placeholder } = useMatchLabels(single);
  const teamName = useTeamName();

  if (m.state === "bye" || m.state === "not_needed") {
    const who = entrants.get(m.a.team_id ?? m.b.team_id ?? -1);
    // Na chave, quem não tem adversário avança; no round robin, folga na
    // rodada (sem ponto); no suíço, recebe o bye (vale vitória); na disputa
    // de posições, fica na posição dele.
    const rest =
      m.part === "round_robin"
        ? "rest"
        : m.part === "swiss"
          ? "swissBye"
          : m.part === "placement"
            ? "placementAlone"
            : "advances";
    return (
      <p className={styles.ghost}>
        {m.state === "not_needed"
          ? `${code(m.key)} · ${t("notNeeded")}`
          : who
            ? t.rich(rest, {
                place: placementPlace(m.index),
                name: () => (
                  <TeamName
                    tenant={tenant}
                    tournament={tournament}
                    team={who}
                    inline
                  />
                ),
              })
            : t("bye")}
      </p>
    );
  }

  const [scoreA, scoreB] = scores(m, t("walkover"));
  const confirmed = m.state === "completed";
  const progress = matchProgress(m);
  const winner = confirmed ? m.result?.winner : undefined;
  const actionable =
    isActionable(m.task) && !m.opponent_playing && !m.turn_elsewhere;
  const name = (side: Schemas["MatchSide"]) => {
    const team = side.team_id != null ? entrants.get(side.team_id) : undefined;
    return team ? teamName(team) : placeholder(side);
  };

  return (
    <div
      className={cn(
        styles.card,
        m.yours && styles.yours,
        actionable && styles.actionable,
        confirmed && styles.completed,
      )}
    >
      <div className={styles.head}>
        <span className={styles.code}>
          <MatchProgressIcon progress={progress} />
          {/* O código na cor de link mostra que o cartão abre a partida. Link
              solto, como no Carbon fora de frase: sem sublinhado, que aparece
              com o cursor em qualquer ponto do cartão (o ::after é do link).
              Quem usa leitor de tela ouve também os dois lados e o estado
              (quem anda de link em link não passa pelo ícone). */}
          <Link
            href={href}
            size="sm"
            className={styles.open}
            aria-label={`${code(m.key)} ${t("matchSides", { a: name(m.a), b: name(m.b) })}, ${t(`progress.${progress}`)}`}
          >
            {code(m.key)}
          </Link>
        </span>
        <span className={styles.bestOf}>
          {t("bestOf", { count: m.best_of })}
        </span>
      </div>
      <MatchCardSide
        tenant={tenant}
        tournament={tournament}
        side={m.a}
        entrants={entrants}
        single={single}
        score={scoreA}
        winner={winner === "a"}
        tentative={!confirmed}
      />
      <MatchCardSide
        tenant={tenant}
        tournament={tournament}
        side={m.b}
        entrants={entrants}
        single={single}
        score={scoreB}
        winner={winner === "b"}
        tentative={!confirmed}
      />
      <MatchCardStatus match={m} />
    </div>
  );
}
