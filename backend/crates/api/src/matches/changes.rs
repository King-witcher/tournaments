//! O que a chave emite no outbox. Depois de toda mudança (`settle`), compara
//! cada partida com como estava antes (`Snapshot`) e, para as que mudaram,
//! avisa a página da partida e a chave, "Seus torneios" de quem joga nelas e,
//! na que passou a ter os dois lados sem estar decidida, os dois (`match.ready`;
//! a que vira W.O. na hora já chega decidida; no suíço, as partidas de cada
//! rodada nova; na disputa de posições, todos os pares no início). No round
//! robin, em que todas as partidas ficam prontas no início, `match.ready` vai
//! para cada time só com a série sugerida a ele: a
//! primeira no início e a seguinte quando ele termina uma série, junto com o
//! adversário livre que a esperava (`progress::notices`); como a sugestão e
//! quem está jogando dependem das séries dos outros, quando mudam avisa "Seus
//! torneios" de todos os times e, para as páginas das séries, o torneio
//! inteiro. Se o torneio encerra ou reabre,
//! avisa o torneio inteiro (ao encerrar, também quem jogou, `finished`); se os mapas contestados mudam, a home da
//! organização (`tenants::organizing_changed`). Os avisos de mapa enviado
//! (para o adversário) e de contestação (para o capitão adversário) saem de quem
//! envia e de quem contesta; o da contestação para a organização, do agendador
//! (`contest_notice`); os do veto (adversário pronto, veto começou), de
//! quem fica pronto ou força o começo. A abertura dos picks por jogador
//! (`match.team_pick_open`, para os jogadores dos dois times, sem dizer nada do
//! que foi escolhido) sai daqui, porque ela abre por qualquer caminho (o último
//! ban, o tempo esgotado, o jogo seguinte, o desfazer). O aviso que pede ação vai
//! só para quem pode agir pela regra do torneio (`acting`); `match.ready` só diz
//! que a série está pronta, e vai para o time. O aviso que pedia uma ação e
//! deixou de valer na mudança (mapa confirmado ou resolvido, veto começado ou
//! acabado, série decidida, adversário que deixou de estar pronto) vira lido (`Mark::resolved`, `notifications::resolve`).

use std::collections::{BTreeSet, HashMap};

use chrono::{DateTime, Utc};
use engine::{
    core::{MapId, Match, MatchId, MatchState, ParticipantId},
    formats::{self as ef, StageBracket},
    veto::{Action, Turn},
};
use sqlx::PgConnection;

use super::{
    acting, announce, finished,
    games::GameStatus,
    key,
    progress::{self, Notices, Suggested},
    result::Confirmation,
    stage::Stage,
};
use crate::{
    notifications::{self, ActionNotice, Resolved},
    outbox::{self, Event, Notice, NoticeKind},
    shared::ApiError,
    teams::StoredTeam,
    tenants,
    tournaments::{self, Address, StoredTournament, TeamAction, TournamentStatus},
};

/// Como cada partida da fase estava antes de uma mudança e, no round robin, a
/// série sugerida a cada time e quem estava jogando.
pub struct Snapshot {
    /// A fase (as marcas são das partidas dela).
    stage: i16,
    marks: HashMap<MatchId, Mark>,
    suggested: Suggested,
    playing: BTreeSet<ParticipantId>,
}

impl Snapshot {
    pub fn of(stage: &Stage) -> Self {
        Self {
            stage: stage.number,
            marks: stage
                .bracket
                .matches()
                .iter()
                .map(|m| (m.id, Mark::of(stage, m)))
                .collect(),
            suggested: progress::suggestions(stage),
            playing: progress::playing(stage),
        }
    }

    /// A fase de que é a foto.
    pub const fn stage(&self) -> i16 {
        self.stage
    }

    /// Os mapas contestados (pelo id).
    fn contested(&self) -> BTreeSet<i64> {
        let games = self.marks.values().flat_map(|m| &m.games);
        games
            .filter(|g| g.2 == GameStatus::Contested)
            .map(|g| g.0)
            .collect()
    }
}

/// Os mapas contestados da fase (pelo id): o que ela deixa esperando a
/// organização.
fn contested(stage: &Stage) -> BTreeSet<i64> {
    stage
        .games
        .iter()
        .filter(|g| g.status == GameStatus::Contested)
        .map(|g| g.id)
        .collect()
}

/// O que se vê de uma partida: estado na chave, mapas, série decidida e o
/// veto (quantos eventos e o último, até onde foi e o jogo com os picks por
/// jogador abertos).
#[derive(PartialEq)]
struct Mark {
    state: MatchState,
    games: Vec<GameMark>,
    result: Option<ResultMark>,
    veto: (usize, Option<i64>),
    veto_phase: Option<VetoPhase>,
    team_pick: Option<u8>,
    /// Os lados com alguém de "Pronto" marcado (`[a, b]`).
    clicked: [bool; 2],
}

/// Até onde foi o veto da partida: os avisos de "Pronto" deixam de valer
/// quando ele começa, e o de "o veto começou", quando ele acaba.
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
enum VetoPhase {
    NotBegun,
    Begun,
    Done,
}

type GameMark = (
    i64,
    i16,
    GameStatus,
    ParticipantId,
    Option<MapId>,
    Option<(i16, i16)>,
);
type ResultMark = (i64, Option<ParticipantId>, Option<(u8, u8)>, Confirmation);

impl Mark {
    fn of(stage: &Stage, m: &Match) -> Self {
        let games = stage
            .games_of(m.id)
            .iter()
            .map(|g| {
                let map = g.map.as_ref().map(|map| map.id);
                (g.id, g.number, g.status, g.winner, map, g.frags)
            })
            .collect();
        let result = stage
            .result(m.id)
            .map(|r| (r.id, r.winner, r.score, r.confirmed_via));
        let veto = stage
            .veto_of(m.id)
            .map_or((0, None), |v| (v.rows.len(), v.rows.last().map(|r| r.id)));
        let team_pick = stage
            .veto_of(m.id)
            .filter(|_| matches!(m.state, MatchState::Ready { .. }))
            .and_then(|v| match v.state.turn() {
                Turn::Act {
                    game,
                    action: Action::TeamPick,
                    ..
                } => Some(game),
                _ => None,
            });
        let veto_phase = stage.veto_of(m.id).map(|v| match v.state.turn() {
            Turn::NotBegun => VetoPhase::NotBegun,
            Turn::Done { .. } => VetoPhase::Done,
            _ => VetoPhase::Begun,
        });
        let clicked = stage.veto_of(m.id).map_or([false; 2], |v| v.clicked());
        Self {
            state: m.state,
            games,
            result,
            veto,
            veto_phase,
            team_pick,
            clicked,
        }
    }

    /// Os avisos da série em `path` que pediam uma ação e deixaram de valer de
    /// `was` para `self`: decidida, nenhum; o mapa que saiu de "enviado" ou de
    /// "contestado" (confirmado, contestado, aceito, resolvido, anulado); o
    /// veto que começou ou acabou; os picks por jogador que fecharam.
    fn resolved(&self, was: &Self, path: &str) -> Vec<Resolved> {
        let completed = |m: &Self| matches!(m.state, MatchState::Completed { .. });
        if completed(self) && !completed(was) {
            return vec![Resolved::at(path, ActionNotice::SERIES)];
        }
        let mut out = Vec::new();
        let left = |status: GameStatus| {
            was.games
                .iter()
                .filter(move |g| g.2 == status)
                .filter(move |g| !self.games.iter().any(|n| n.1 == g.1 && n.2 == status))
                .map(|g| g.1)
        };
        for game in left(GameStatus::Pending) {
            out.push(Resolved::at(path, &[ActionNotice::GameReported]).with("game", game));
        }
        for game in left(GameStatus::Contested) {
            let codes = &[ActionNotice::ContestReceived, ActionNotice::GameContested];
            out.push(Resolved::at(path, codes).with("game", game));
        }
        let begun = Some(VetoPhase::Begun);
        if was.veto_phase < begun && self.veto_phase >= begun {
            let codes = &[ActionNotice::MatchReady, ActionNotice::OpponentReady];
            out.push(Resolved::at(path, codes));
        }
        let done = Some(VetoPhase::Done);
        if was.veto_phase != done && self.veto_phase == done {
            out.push(Resolved::at(path, &[ActionNotice::VetoStarted]));
        }
        if let Some(game) = was.team_pick
            && self.team_pick != Some(game)
        {
            out.push(Resolved::at(path, &[ActionNotice::TeamPickOpen]).with("game", game));
        }
        out
    }

    /// O lado que deixou de ter alguém pronto (desfez, ou marcou noutra série)
    /// antes do veto começar: o "adversário pronto" do outro lado não vale
    /// mais.
    fn unready(&self, was: &Self, stage: &Stage, path: &str) -> Vec<Resolved> {
        let Some((a, b)) = ready(self.state) else {
            return Vec::new();
        };
        if self.veto_phase >= Some(VetoPhase::Begun) {
            return Vec::new();
        }
        [(0, b), (1, a)]
            .into_iter()
            .filter(|&(i, _)| was.clicked[i] && !self.clicked[i])
            .filter_map(|(_, opponent)| stage.entrant(opponent))
            .map(|team| {
                let users = team.members.iter().map(|m| m.user_id);
                Resolved::at(path, &[ActionNotice::OpponentReady]).of(users)
            })
            .collect()
    }

    /// Ninguém enviou mapa nem mexeu no veto.
    const fn untouched(&self) -> bool {
        self.games.is_empty() && self.veto.0 == 0
    }
}

const fn sides(state: MatchState) -> Option<(ParticipantId, ParticipantId)> {
    match state {
        MatchState::Ready { a, b } | MatchState::Completed { a, b, .. } => Some((a, b)),
        _ => None,
    }
}

const fn ready(state: MatchState) -> Option<(ParticipantId, ParticipantId)> {
    match state {
        MatchState::Ready { a, b } => Some((a, b)),
        _ => None,
    }
}

/// Depois de `settle`: emite o que mudou de `before` para `after`. `status`
/// é o do torneio depois da mudança.
pub async fn settled(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    before: &Snapshot,
    after: &Stage,
    status: TournamentStatus,
) -> Result<(), ApiError> {
    let audience = tournament.address();
    let mut players = BTreeSet::new();
    // As mudanças de cada partida e a de "Seus torneios" vão juntas, numa ida
    // ao banco (os avisos saem no meio, cada um na sua).
    let mut changed = Vec::new();
    let mut resolved = Vec::new();
    for m in after.bracket.matches() {
        let now = Mark::of(after, m);
        let was = before.marks.get(&m.id);
        if was == Some(&now) {
            continue;
        }
        let key = key::public(after.number, m.id);
        if let Some(was) = was {
            let path = match_path(&audience, &key);
            resolved.extend(now.resolved(was, &path));
            resolved.extend(now.unready(was, after, &path));
        }
        changed.push(Event::Tournament {
            tenant: audience.tenant.clone(),
            tournament: audience.slug.clone(),
            match_key: Some(key.clone()),
        });
        let was_sides = was.and_then(|w| sides(w.state));
        for (a, b) in [sides(m.state), was_sides].into_iter().flatten() {
            players.extend(
                [a, b]
                    .iter()
                    .filter_map(|p| after.entrant(*p))
                    .flat_map(StoredTeam::user_ids),
            );
        }
        if let (Some(game), Some((a, b))) = (now.team_pick, ready(m.state))
            && was.and_then(|w| w.team_pick) != Some(game)
        {
            team_pick_open(conn, &audience, after, &key, (a, b), game).await?;
        }
        let decided = |mark: &Mark| mark.result.as_ref().map(|r| (r.1, r.2));
        if decided(&now).is_some() && was.map(decided) != Some(decided(&now)) {
            announce::series_decided(conn, &audience, after, m).await?;
        }
    }
    let suggested = progress::suggestions(after);
    let playing = progress::playing(after);
    let notices = if is_league(&after.bracket) {
        progress::notices(
            after,
            &before.suggested,
            |id| before.marks.get(&id).map(|m| (m.state, m.untouched())),
            &suggested,
            &playing,
        )
    } else {
        ready_notices(Some(before), &after.bracket)
    };
    for (id, pair, to) in notices {
        match_ready(
            conn,
            &audience,
            &after.entrants,
            &key::public(after.number, id),
            pair,
            &to,
        )
        .await?;
    }
    if before.suggested != suggested || before.playing != playing {
        players.extend(after.entrants.iter().flat_map(StoredTeam::user_ids));
    }
    if before.playing != playing {
        changed.push(Event::Tournament {
            tenant: audience.tenant.clone(),
            tournament: audience.slug.clone(),
            match_key: None,
        });
    }
    changed.push(Event::me(players));
    outbox::emit_all(conn, changed).await?;
    notifications::resolve(conn, &resolved).await?;
    if status != tournament.status {
        tournaments::changed(conn, tournament.id).await?;
        if status == TournamentStatus::Finished {
            finished::finished(conn, tournament, after).await?;
        }
    }
    // Contestou, resolveu, corrigiu, anulou, deu W.O.: a lista de mapas
    // contestados da home da organização mudou.
    if before.contested() != contested(after) {
        tenants::organizing_changed(conn, tournament.tenant).await?;
    }
    Ok(())
}

/// Ao iniciar a fase `stage` (a 1 com o torneio): os lados das partidas que
/// já nascem prontas (no round robin, a primeira de cada time) e o anúncio
/// no Discord.
pub async fn started(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    stage: i16,
    bracket: &StageBracket,
    entrants: &[StoredTeam],
) -> Result<(), ApiError> {
    let audience = tournament.address();
    let notices = if is_league(bracket) {
        progress::first_notices(bracket)
    } else {
        ready_notices(None, bracket)
    };
    for (id, pair, to) in notices {
        let key = key::public(stage, id);
        match_ready(conn, &audience, entrants, &key, pair, &to).await?;
    }
    announce::started(conn, &audience, stage).await?;
    Ok(())
}

fn is_league(bracket: &StageBracket) -> bool {
    matches!(bracket.format(), ef::StageFormat::RoundRobin(_))
}

/// Na eliminação, no suíço e na disputa de posições, quem recebe `match.ready`
/// de qual partida (com os lados dela) depois de uma mudança de `before`
/// (`None`: o início) para `after`: os dois lados da partida que passou a estar
/// pronta com eles. O round robin, com todas prontas desde o início, é
/// `progress::notices`.
fn ready_notices(before: Option<&Snapshot>, after: &StageBracket) -> Notices {
    let was = |id: MatchId| before.and_then(|b| b.marks.get(&id)).map(|m| m.state);
    after
        .matches()
        .iter()
        .filter_map(|m| {
            let pair = ready(m.state)?;
            let fresh = was(m.id).and_then(ready) != Some(pair);
            fresh.then(|| (m.id, pair, vec![pair.0, pair.1]))
        })
        .collect()
}

/// `match.ready` da partida `key`, de lados `(a, b)`, para os jogadores dos
/// times `to` (um ou os dois lados), com o nome do outro lado.
async fn match_ready(
    conn: &mut PgConnection,
    audience: &Address,
    entrants: &[StoredTeam],
    key: &str,
    (a, b): (ParticipantId, ParticipantId),
    to: &[ParticipantId],
) -> Result<(), sqlx::Error> {
    let entrant = |p: ParticipantId| entrants.iter().find(|e| e.id == p.0);
    let (Some(team_a), Some(team_b)) = (entrant(a), entrant(b)) else {
        return Ok(());
    };
    let sides = [(a, team_a, team_b), (b, team_b, team_a)];
    for (_, to, opponent) in sides.into_iter().filter(|(p, ..)| to.contains(p)) {
        let notice = Notice {
            kind: NoticeKind::MatchReady {
                tournament: audience.name.clone(),
                match_key: key.to_owned(),
                opponent: opponent.display_name(),
            },
            path: match_path(audience, key),
        };
        outbox::emit(conn, Event::notice(to.user_ids(), notice)).await?;
    }
    Ok(())
}

/// Os picks por jogador da partida `game` abriram: aviso para quem escolhe nos
/// dois times e está na comunidade (todos, ou só o capitão, pela regra).
async fn team_pick_open(
    conn: &mut PgConnection,
    audience: &Address,
    stage: &Stage,
    key: &str,
    (a, b): (ParticipantId, ParticipantId),
    game: u8,
) -> Result<(), sqlx::Error> {
    let rule_open = stage.team_rules.open_to_all(TeamAction::Pick);
    let players = [a, b]
        .into_iter()
        .filter_map(|p| stage.entrant(p))
        .flat_map(|t| {
            t.members
                .iter()
                .filter(move |m| !m.left && (rule_open || m.user_id == t.captain))
                .map(|m| m.user_id)
        });
    let notice = Notice {
        kind: NoticeKind::TeamPickOpen {
            tournament: audience.name.clone(),
            match_key: key.to_owned(),
            game: i16::from(game),
        },
        path: match_path(audience, key),
    };
    outbox::emit(conn, Event::notice(players, notice)).await
}

fn match_path(audience: &Address, key: &str) -> String {
    format!("{}/matches/{key}", audience.path())
}

/// O time `from` enviou o mapa `game` da partida `key`: aviso para quem responde
/// por `to`, o adversário, com o prazo para confirmar ou contestar.
pub async fn game_reported(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    key: &str,
    game: i16,
    (from, to): (&StoredTeam, &StoredTeam),
    confirm_by: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let audience = tournament.address();
    let notice = Notice {
        kind: NoticeKind::GameReported {
            tournament: audience.name.clone(),
            match_key: key.to_owned(),
            game,
            opponent: from.display_name(),
            confirm_by,
        },
        path: match_path(&audience, key),
    };
    let actors = acting::audience(to, tournament.setup.team_rules, TeamAction::Report);
    outbox::emit(conn, Event::notice(actors, notice)).await
}

/// `player` (o apelido) contestou o mapa `game` da partida `key`: aviso na hora
/// para `captain`, o capitão adversário, que pode aceitar.
pub async fn contest_received(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    key: &str,
    game: i16,
    player: &str,
    captain: i64,
) -> Result<(), sqlx::Error> {
    let audience = tournament.address();
    let notice = Notice {
        kind: NoticeKind::ContestReceived {
            tournament: audience.name.clone(),
            match_key: key.to_owned(),
            game,
            player: player.to_owned(),
        },
        path: match_path(&audience, key),
    };
    outbox::emit(conn, Event::notice([captain], notice)).await
}

/// `captain` (o apelido) aceitou a contestação do mapa `game` da partida `key`:
/// aviso para `to`, quem contestou, conferir o resultado que ficou.
pub async fn contest_accepted(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    key: &str,
    game: i16,
    to: i64,
    captain: &str,
) -> Result<(), sqlx::Error> {
    let audience = tournament.address();
    let notice = Notice {
        kind: NoticeKind::ContestAccepted {
            tournament: audience.name.clone(),
            match_key: key.to_owned(),
            game,
            player: captain.to_owned(),
        },
        path: match_path(&audience, key),
    };
    outbox::emit(conn, Event::notice([to], notice)).await
}

/// O mapa `game` da partida `key`, contestado por `player` (o apelido), continua
/// sem resposta: aviso para organizers e owner, menos os de `except`.
pub async fn game_contested(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    key: &str,
    game: i16,
    player: &str,
    except: [Option<i64>; 2],
) -> Result<(), sqlx::Error> {
    let audience = tournament.address();
    let staff = tenants::staff(conn, tournament.tenant).await?;
    let notice = Notice {
        kind: NoticeKind::GameContested {
            tournament: audience.name.clone(),
            match_key: key.to_owned(),
            game,
            player: player.to_owned(),
        },
        path: match_path(&audience, key),
    };
    let to = staff.into_iter().filter(|u| !except.contains(&Some(*u)));
    outbox::emit(conn, Event::notice(to, notice)).await
}

/// O veto da partida `key` começou: aviso para quem age nele pelos dois lados,
/// com o nome do outro.
pub async fn veto_started(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    stage: &Stage,
    key: &str,
    (a, b): (ParticipantId, ParticipantId),
) -> Result<(), ApiError> {
    let audience = tournament.address();
    let (Some(a), Some(b)) = (stage.entrant(a), stage.entrant(b)) else {
        return Ok(());
    };
    for (to, opponent) in [(a, b), (b, a)] {
        let notice = Notice {
            kind: NoticeKind::VetoStarted {
                tournament: audience.name.clone(),
                match_key: key.to_owned(),
                opponent: opponent.display_name(),
            },
            path: match_path(&audience, key),
        };
        outbox::emit(
            conn,
            Event::notice(acting::veto_audience(stage, to), notice),
        )
        .await?;
    }
    Ok(())
}

/// `opponent` (o nome do time) está pronto para o veto da partida `key`:
/// aviso para `to`, quem ainda falta marcar "Pronto" do outro lado.
pub async fn opponent_ready(
    conn: &mut PgConnection,
    tournament: &StoredTournament,
    key: &str,
    to: &[i64],
    opponent: &str,
) -> Result<(), ApiError> {
    let audience = tournament.address();
    let notice = Notice {
        kind: NoticeKind::OpponentReady {
            tournament: audience.name.clone(),
            match_key: key.to_owned(),
            opponent: opponent.to_owned(),
        },
        path: match_path(&audience, key),
    };
    outbox::emit(conn, Event::notice(to.iter().copied(), notice)).await?;
    Ok(())
}
