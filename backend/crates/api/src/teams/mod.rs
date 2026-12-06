//! Times de um torneio: quem ocupa um lado da chave em todos os modos. No
//! duelo, cada inscrito é um time de um jogador, que o banco cria junto com a
//! inscrição e apaga com ela (`participants` não sabe de time). Aqui ficam o
//! time com os jogadores (`StoredTeam`, que a chave em `matches` carrega por
//! `seeded`, ou `seeded_in` para vários torneios, a página da pessoa em
//! `members` por `by_ids`, e o time de alguém em vários torneios de uma vez,
//! `of_user_in`, para `/me/tournaments` e o perfil do membro; um time só,
//! `find`, e quem já jogou por ele, `former_players`, para a página do time)
//! e como a API o
//! mostra (`Team`), o seeding antes de iniciar (`seeding`; `lifecycle` fecha a
//! ordem por `finalize_seeding` ao iniciar) e a desistência, que é do time
//! (`withdraw`, marcada pelo organizador; `withdraw_departing`, quando o
//! último jogador do time sai da comunidade). A rota da desistência fica em
//! `lifecycle`, que dá os W.O. pela chave. Nas fases da 2 em diante, a
//! presença confirmada e o seed de cada time (`stage_teams`, gravados pelo
//! domínio `stages`) vêm com o time (`StoredTeam::stages`), e
//! `stage_entrants` dá os times de uma fase com o seed dela.
//!
//! No TDM (times de 2 a 4): a formação antes do início (`formation`: ver os
//! times e os reservas, salvar o arranjo inteiro; o sorteio, que lê o rating,
//! fica em `lifecycle` com `draw_teams`), o nome e o capitão e a
//! substituição durante o torneio (`roster`, também com jogador de outro
//! time da chave), o jogador tirado do time sem substituto, para a reserva ou
//! para fora do torneio (`removal`; o próprio jogador saindo do time é
//! `leave_team`, chamado pela rota de `lifecycle`), e juntar dois times, em
//! que o outro desiste (`merge`, com a rota em `lifecycle`). O time
//! desistido guarda o capitão de quando desistiu, que dá o nome ao time sem
//! nome (`StoredTeam::former_captain` quando ele foi para outro time), e pode
//! ficar sem jogadores (deu todos a outros times): continua na chave e some
//! ao desfazer o início (`delete_empty_teams`). Também os
//! reservas que entram depois do início, pelo botão ou pela organização, e o
//! que sai da reserva (`reserves`), e o time desfalcado esperando a
//! organização (`lineup`: `lineup_changed`, chamado por todo caminho que muda o
//! elenco em andamento, e "Manter desfalcado"). A
//! escalação de cada mapa (quem está no time e na comunidade no envio) é
//! gravada pelo banco.
//! No registro de auditoria, o time é o alvo dos `team.*` pelo nome
//! (`audit_target`; no duelo, o jogador).

mod db;
mod formation;
mod lineup;
mod merge;
mod removal;
mod reserves;
mod roster;
mod seed_order;
mod seeding;
mod team;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use db::{
    UserTeam, by_ids, check_in_stage, clear as clear_teams, clear_stage_seeds, clear_stages,
    clear_start_marks, create as create_team, delete_empty as delete_empty_teams,
    find as find_team, former_players, of_user_in, players, save_stage_seeds, save_start_ratings,
    save_teams_seed, seeded, seeded_in, undo_stage_check_in, withdraw, withdraw_departing,
};
pub use formation::{editable as formation_editable, formation};
pub use lineup::{bracket_done_changed, lineup_changed, member_changed};
pub use merge::merge as merge_teams;
pub use removal::{Departure, leave as leave_team};
pub use seeding::finalize as finalize_seeding;
pub use team::{StoredMember, StoredTeam, audit_target, captain_passed, stage_entrants};
pub use types::{DrawMethod, DrawTeams, Team, TeamFormation, TeamMember, TeamMerge, TeamPath};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(seeding::get_seeding, seeding::put_seeding))
        .routes(routes!(seeding::shuffle_seeding))
        .routes(routes!(formation::get_teams))
        .routes(routes!(formation::save_team_formation))
        .routes(routes!(roster::update_team))
        .routes(routes!(roster::substitute))
        .routes(routes!(removal::remove_player))
        .routes(routes!(lineup::keep_shorthanded))
        .routes(routes!(reserves::join_reserve, reserves::leave_reserve))
        .routes(routes!(reserves::add_reserve))
}
