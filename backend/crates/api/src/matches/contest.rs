//! Quem contesta uma partida e até quando (o envio e as respostas ficam em
//! `report`).
//!
//! - Pendente: quem a regra do torneio deixa (`acting`) entre os jogadores da
//!   série, menos quem a enviou, também o colega que discorda do que o próprio
//!   time enviou. Confirmar é só do outro time.
//! - Confirmada pelo adversário ou pelo fim do prazo (a contestação tardia):
//!   as mesmas pessoas, até a próxima série de um dos dois lados começar
//!   (veto começado ou partida enviada depois do envio desta; a fase seguinte
//!   começada também), com o torneio
//!   em andamento. A partida volta a contestada e, se a série estava decidida
//!   por ela, a série reabre e a chave é refeita (`correction`). Fica fechada
//!   quando reabrir contradiz uma série decidida depois (um W.O. na seguinte,
//!   por exemplo), quando a série acabou em W.O. e quando a organização
//!   confirmou ou lançou a partida (ela já olhou).
//!
//! Contestada, a partida espera o capitão do time adversário de quem contestou,
//! que pode aceitar (`accept`), e a organização, avisada só depois de
//! `STAFF_NOTICE_SECONDS` (`contest_notice`), para não ser incomodada à toa.
//! Quem contesta pode propor o resultado certo (`proposal`); quem aceita manda
//! os valores dela, pelas mesmas rotas de sempre.

use engine::{
    core::{Match, ParticipantId},
    series,
};
use sqlx::PgConnection;

use super::{
    actions,
    correction::{self, Change},
    db::NewGame,
    games::{GameStatus, StoredGame, series_games},
    outcome,
    result::Confirmation,
    stage::Stage,
    types::GameInput,
    veto,
};
use crate::{
    shared::ApiError,
    teams::StoredTeam,
    tournaments::{TeamAction, TournamentStatus},
};

/// 409: a contestação tardia já não vale.
pub const CLOSED: ApiError = ApiError::conflict("match.contest_closed");
/// 422: o resultado proposto, ou o aceito, é o que foi enviado.
pub const UNCHANGED: ApiError = ApiError::invalid("match.contest_unchanged");

/// Quanto tempo o capitão adversário tem antes de a organização ser avisada. O
/// aceite pede o placar certo: menos que isso venceria com ele ainda digitando.
pub const STAFF_NOTICE_SECONDS: f64 = 60.0;

/// O capitão que responde a uma contestação de `by` na partida de lados `sides`:
/// o do outro time. `None` se `by` não está mais em nenhum dos dois.
pub fn opposing_captain(
    stage: &Stage,
    (a, b): (ParticipantId, ParticipantId),
    by: i64,
) -> Option<i64> {
    let side = stage.participant_of(by)?;
    let other = if side == a {
        b
    } else if side == b {
        a
    } else {
        return None;
    };
    stage.entrant(other).and_then(StoredTeam::acting_captain)
}

/// Quem pode aceitar agora a contestação da partida `g`; `None` se ela não está
/// contestada, ou se só a organização pode resolver (quem contestou excluiu a
/// conta ou saiu do time).
pub fn accepter(stage: &Stage, g: &StoredGame) -> Option<i64> {
    if g.status != GameStatus::Contested {
        return None;
    }
    opposing_captain(stage, g.sides(), g.contested_by?)
}

/// `new` é o resultado que a partida `g` já tem.
pub fn same_result(g: &StoredGame, new: &NewGame) -> bool {
    g.frags == Some(new.frags) && g.map.as_ref().map(|map| map.id) == Some(new.map)
}

/// O resultado que a contestação da partida `g` propõe, pelas regras de quem vai
/// aplicá-lo (`accept`), também na contestação tardia, com a série já decidida.
/// Erros: os do envio e 422 `match.contest_unchanged`.
pub async fn proposal(
    conn: &mut PgConnection,
    stage: &Stage,
    m: &Match,
    g: &StoredGame,
    input: &GameInput,
) -> Result<NewGame, ApiError> {
    let maps = actions::map_ids(conn, input).await?;
    let new = outcome::game(g.number, g.sides(), input, &maps)?;
    veto::check_map(stage, m.id, g.number, new.map)?;
    if same_result(g, &new) {
        return Err(UNCHANGED);
    }
    let games = stage.games_of(m.id);
    let index = actions::game_index(g.number, games.len())?;
    let candidate = new.series_game(series::GameStatus::Confirmed);
    series::put(m.best_of, &series_games(&games), index, candidate)?;
    Ok(new)
}

/// `user_id` pode contestar agora a partida `g` da série `m`.
pub fn allowed(
    user_id: i64,
    status: TournamentStatus,
    stage: &Stage,
    m: &Match,
    g: &StoredGame,
) -> bool {
    let plays = stage
        .participant_of(user_id)
        .and_then(|p| g.side_of(p))
        .is_some();
    if !plays
        || !stage.may(user_id, TeamAction::Report)
        || g.reported_by == Some(user_id)
        || status != TournamentStatus::InProgress
    {
        return false;
    }
    match g.status {
        GameStatus::Pending => true,
        GameStatus::Contested => false,
        GameStatus::Confirmed => late(stage, m, g).is_ok(),
    }
}

/// A contestação tardia da partida confirmada `g` da série `m`, com o torneio
/// em andamento: o que ela muda na série decidida (`None` se a série não
/// estava decidida, ou continua decidida igual). Erro `CLOSED` se não vale
/// mais.
pub fn late(stage: &Stage, m: &Match, g: &StoredGame) -> Result<Option<Change>, ApiError> {
    let by_player = g.reported_side.is_some()
        && matches!(
            g.confirmed_via,
            Some(Confirmation::Opponent | Confirmation::Deadline)
        );
    let walkover = stage
        .result(m.id)
        .is_some_and(|r| r.confirmed_via != Confirmation::Maps);
    // A fase seguinte começada é a próxima série de todos os lados.
    if g.status != GameStatus::Confirmed
        || !by_player
        || walkover
        || stage.next_started
        || moved_on(stage, g)
    {
        return Err(CLOSED);
    }
    let games = stage.games_of(m.id);
    let mut after = series_games(&games);
    let index = games
        .iter()
        .position(|x| x.id == g.id)
        .ok_or_else(ApiError::internal)?;
    after[index].status = series::GameStatus::Contested;
    let decided = series::evaluate(m.best_of, &after).decided;
    let change = correction::series_change(stage.result(m.id), decided, g.sides());
    if let Some(change) = &change {
        correction::check(stage, m.id, change).map_err(|_| CLOSED)?;
    }
    Ok(change)
}

/// Um dos lados da partida `g` já foi para outra série depois do envio
/// dela: o veto começou ou uma partida foi enviada (ou lançada).
fn moved_on(stage: &Stage, g: &StoredGame) -> bool {
    let theirs = |(a, b)| [g.side_a, g.side_b].iter().any(|s| *s == a || *s == b);
    let played = stage
        .games
        .iter()
        .any(|o| o.match_id != g.match_id && theirs(o.sides()) && o.reported_at > g.reported_at);
    let vetoed = stage.vetoes.iter().any(|v| {
        v.match_id != g.match_id
            && theirs(v.sides)
            && veto::begun_at(stage, v.match_id).is_some_and(|at| at > g.reported_at)
    });
    played || vetoed
}
