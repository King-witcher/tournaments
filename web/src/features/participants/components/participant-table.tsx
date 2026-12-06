import { getTranslations } from "next-intl/server";
import { TournamentInviteButton } from "@/features/invites/components/tournament-invite-button";
import { shownNickname } from "@/features/members/lib/nickname";
import { SeedingLink } from "@/features/teams/components/seeding-link";
import { teamPath } from "@/features/teams/lib/team-path";
import {
  getFormation,
  getSeedingSummary,
  getTeamName,
} from "@/features/teams/server";
import {
  hasStarted,
  invitesAllowed,
  participantsEditable,
} from "@/features/tournaments/lib/status";
import { loadTournament } from "@/features/tournaments/server";
import { serverApi } from "@/shared/api/server";
import { Avatar } from "@/shared/ui/avatar";
import { DataTable } from "@/shared/ui/data-table";
import { Link } from "@/shared/ui/link";
import { LocalDateTime } from "@/shared/ui/local-date-time";
import { Section } from "@/shared/ui/section";
import { PARTICIPANTS_ID } from "../lib/focus";
import { getParticipants } from "../server";
import { AddParticipantButton } from "./add-participant-button";
import { ParticipantActions } from "./participant-actions";
import { ParticipantState } from "./participant-state";
import styles from "./participant-table.module.scss";

type Props = { tenant: string; slug: string };

/**
 * A aba Inscritos: a tabela com seed (depois de iniciar, na ordem da chave),
 * apelido (link para a pessoa na comunidade), no TDM o time (link para a
 * página dele), estado e data de inscrição,
 * com busca e paginação. Para a organização, "Link de inscrição" ao lado do
 * título (no rascunho e até o início), no duelo a ordem da chave (a frase
 * embaixo do título e "Definir a ordem"), "Inscrever alguém" na barra e, por
 * linha, marcar ou desmarcar o check-in, tirar do torneio (até começar) e, no
 * duelo, marcar a desistência (em andamento; no TDM, ela é do time e fica no
 * ⋯ dele). Fica em `<Suspense>`.
 */
export async function ParticipantTable({ tenant, slug }: Props) {
  const loaded = await loadTournament(tenant, slug);
  if (loaded.kind !== "ok") return null;

  const { me, tournament } = loaded;
  const { status, max_participants: max } = tournament;
  const organizer = me.role !== "player";
  const started = hasStarted(status);
  const canManage = organizer && participantsEditable(status);
  const api = await serverApi();
  const tdm = tournament.mode === "tdm";
  const [t, tMember, participants, members, seeding, formation, teamName] =
    await Promise.all([
      getTranslations("Participants"),
      getTranslations("Member"),
      getParticipants(tenant, slug).then((list) => list ?? []),
      canManage
        ? api
            .GET("/tenants/{slug}/members", {
              params: { path: { slug: tenant } },
            })
            .then(({ data }) => data ?? [])
            .catch(() => [])
        : [],
      organizer && !tdm ? getSeedingSummary(tenant, tournament) : undefined,
      tdm ? getFormation(tenant, slug) : undefined,
      getTeamName(),
    ]);
  const teams = new Map(
    (formation?.teams ?? []).map((team) => [team.id, team]),
  );
  // A coluna Time só com algum time formado.
  const showTeam = participants.some(
    (p) => p.team_id != null && teams.has(p.team_id),
  );
  // Depois de iniciar, na ordem da chave (quem ficou de fora, sem seed, no fim).
  const listed = started
    ? participants.toSorted(
        (a, b) => (a.seed ?? Infinity) - (b.seed ?? Infinity),
      )
    : participants;
  const registered = new Set(participants.map((p) => p.user_id));
  const candidates = members
    .filter((m) => !registered.has(m.user_id))
    .map((m) => ({ userId: m.user_id, nickname: m.nickname }));
  // O botão fica à vista enquanto a organização pode inscrever; sem vaga ou
  // sem ninguém da comunidade de fora, desabilitado com o motivo.
  const addBlocked =
    participants.length >= max
      ? t("add.full")
      : candidates.length === 0
        ? t("add.noCandidates")
        : undefined;
  // Antes de abrir, todos estão sem check-in; se o check-in foi desligado e ligado de
  // novo, os que já fizeram continuam marcados.
  const showCheckIn =
    tournament.check_in &&
    (!["draft", "registration"].includes(status) ||
      participants.some((p) => p.checked_in));
  // Só com o que dizer: sem check-in valendo, ninguém tem marca na coluna.
  const showState =
    showCheckIn || participants.some((p) => p.left || p.withdrawn || p.dropped);

  const rows = listed.map((p) => {
    const checkIn =
      organizer && status === "check_in"
        ? p.checked_in
          ? ("unmark" as const)
          : ("mark" as const)
        : undefined;
    // A desistência é do time dele (no duelo, o time de um jogador). No TDM,
    // fica no ⋯ do time, em Times: aqui pareceria ser só dele.
    const withdrawTeam =
      organizer &&
      tournament.mode !== "tdm" &&
      status === "in_progress" &&
      p.seed != null &&
      !p.withdrawn
        ? (p.team_id ?? null)
        : null;
    const hasActions =
      checkIn !== undefined || canManage || withdrawTeam != null;
    const nickname = shownNickname(p.nickname, tMember("deletedAccount"));
    const team = p.team_id != null ? teams.get(p.team_id) : undefined;
    return {
      id: String(p.user_id),
      search: nickname,
      // Quem saiu da comunidade não tem mais página nela.
      href: p.left ? undefined : `/${tenant}/members/${p.user_id}`,
      cells: {
        seed: p.seed != null ? t("seed", { seed: p.seed }) : "",
        name: (
          <span className={styles.name}>
            <Avatar src={p.avatar_url} name={nickname} />
            {nickname}
          </span>
        ),
        state: (
          <ParticipantState
            participant={p}
            showCheckIn={showCheckIn}
            started={started}
          />
        ),
        team: team ? (
          <Link href={teamPath(tenant, slug, team.id)}>{teamName(team)}</Link>
        ) : (
          ""
        ),
        registeredAt: <LocalDateTime value={p.registered_at} />,
      },
      actions: hasActions ? (
        <ParticipantActions
          tenant={tenant}
          tournament={slug}
          userId={p.user_id}
          nickname={nickname}
          checkIn={checkIn}
          remove={canManage}
          withdrawTeam={withdrawTeam}
        />
      ) : undefined,
    };
  });

  return (
    // tabIndex -1: recebe o foco quando a linha da ação some (tirar alguém).
    <div id={PARTICIPANTS_ID} tabIndex={-1}>
      <Section
        title={t("title", { count: participants.length, max })}
        description={seeding?.text}
        action={
          organizer && (
            <>
              {invitesAllowed(status) && !me.deletion_scheduled_for && (
                <TournamentInviteButton
                  tenant={tenant}
                  tournament={tournament}
                />
              )}
              {seeding?.editable && <SeedingLink tenant={tenant} slug={slug} />}
            </>
          )
        }
      >
        <DataTable
          label={t("title", { count: participants.length, max })}
          primaryColumn="name"
          columns={[
            ...(started
              ? [{ key: "seed", header: t("columns.seed"), secondary: true }]
              : []),
            { key: "name", header: t("columns.member") },
            ...(showTeam
              ? [{ key: "team", header: t("columns.team"), secondary: true }]
              : []),
            ...(showState
              ? [{ key: "state", header: t("columns.state") }]
              : []),
            {
              key: "registeredAt",
              header: t("columns.registeredAt"),
              secondary: true,
            },
          ]}
          rows={rows}
          toolbar={
            canManage ? (
              <AddParticipantButton
                tenant={tenant}
                tournament={slug}
                candidates={candidates}
                blocked={addBlocked}
              />
            ) : undefined
          }
          empty={{ text: t("empty") }}
        />
      </Section>
    </div>
  );
}
