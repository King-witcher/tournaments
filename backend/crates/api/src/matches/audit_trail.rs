//! O que a organização faz numa série, no registro de auditoria (o que o
//! jogador faz já fica no histórico da série, e não entra): o alvo é a série,
//! pela chave pública (`details.match_key`, com o número do mapa em
//! `details.game`), e o resultado de um mapa vai nos nomes do `GameInput`
//! (`map`, `a_frags`, `b_frags`), para o antes/depois.

use serde_json::{Value, json};

use super::{
    games::StoredGame,
    key::MatchKey,
    result::{Side, StoredResult},
    types::GameInput,
};
use crate::{
    audit::{Action, Changes, Entry, Target, TargetType},
    tenants::TenantMember,
    tournaments::StoredTournament,
};

/// Um evento de `member` sobre a série `key`, com a nota que ele escreveu,
/// se escreveu.
pub fn entry<R>(
    member: &TenantMember<R>,
    tournament: &StoredTournament,
    action: Action,
    key: &MatchKey,
    comment: Option<&str>,
) -> Entry {
    let key = key.public();
    let entry = tournament
        .audit_by(action, member.user.id)
        .target(Target::new(TargetType::Match, None, &key))
        .detail("match_key", key);
    match comment {
        Some(comment) => entry.detail("comment", comment),
        None => entry,
    }
}

/// O mapa `number` da série: `entry` com `details.game`.
pub fn game_entry<R>(
    member: &TenantMember<R>,
    tournament: &StoredTournament,
    action: Action,
    key: &MatchKey,
    number: i16,
    comment: Option<&str>,
) -> Entry {
    entry(member, tournament, action, key, comment).detail("game", number)
}

/// O mapa gravado como o `GameInput` o escreveria; `{}` sem mapa.
fn stored(game: Option<&StoredGame>) -> Value {
    let Some(game) = game else {
        return json!({});
    };
    let (a_frags, b_frags) = game.frags.unzip();
    json!({
        "map": game.map.as_ref().map(|m| m.slug.as_str()),
        "a_frags": a_frags,
        "b_frags": b_frags,
    })
}

/// De `before` (o mapa que havia, enviado, contestado ou confirmado; `None`:
/// nenhum) para o que a organização lançou.
pub fn game_changes(before: Option<&StoredGame>, after: &GameInput) -> Changes {
    let after = json!({
        "map": after.map,
        "a_frags": after.a_frags,
        "b_frags": after.b_frags,
    });
    Changes::between(&stored(before), &after)
}

/// O mapa como está (o que a organização confirmou), em `details.result`.
pub fn game_result(game: &StoredGame) -> Value {
    stored(Some(game))
}

/// A série decidida, para o antes/depois de `match.result_set`: o lado que
/// venceu (`null`: a série par empatada) e os mapas de cada lado (`null` no
/// W.O.).
pub fn series_result(result: &StoredResult) -> Value {
    let winner = result
        .winner
        .map(|w| if w == result.side_a { Side::A } else { Side::B });
    json!({ "winner": winner, "score": result.score.map(|(a, b)| [a, b]) })
}

/// O W.O. para `winner`, como `series_result`.
pub fn walkover(winner: Side) -> Value {
    json!({ "winner": winner, "score": null })
}
