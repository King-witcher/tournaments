//! Os avisos que o Discord recebe e o texto de cada um, em português,
//! espanhol e inglês. É a exceção à regra de a API devolver só códigos (como o
//! email, em `auth/emails.rs`): a mensagem sai da API direto para outro serviço, sem
//! passar pelo front, que só traduz o que a pessoa lê no site.
//!
//! Um aviso novo (como os do veto) entra aqui com uma linha em
//! `CATALOG`: o código é o do `Notice` ou do `Announce` do outbox, e o texto
//! usa os parâmetros dele entre chaves. O resto (fila, ritmo, interruptor da
//! comunidade, menções) vale para todos. O texto também ganha, sem constar
//! dos parâmetros: `{link}` (o endereço no site, no idioma da configuração),
//! `{to}` (quem o aviso procura, ver `To`), `{score_part}` (` (2-1)` se
//! houver placar), e o `tournament` no idioma da configuração quando o torneio
//! o traduz. Lista de `{rank, player}` (o pódio) vira uma linha por item.

use serde_json::Value;

use crate::shared::Locale;

/// A quem o aviso se dirige (`{to}`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum To {
    /// A ninguém: o aviso é para o canal.
    Nobody,
    /// Os jogadores da partida: mencionados (se a comunidade quer e eles
    /// vincularam o Discord) ou, sem isso, pelo apelido.
    Players,
    /// A organização: só quem vinculou o Discord é mencionado.
    Staff,
}

pub struct Spec {
    /// Código do `Notice`/`Announce` (`match.ready`).
    pub code: &'static str,
    /// Ligado numa configuração nova.
    pub default_on: bool,
    pub to: To,
    /// Avisos iguais ainda na fila viram um só, juntando quem se dirige
    /// (a partida pronta chega uma vez por lado).
    pub merge: bool,
    /// Variante de outro aviso, sem interruptor próprio: sai se aquele está
    /// ligado, e a tela de configurações não a lista.
    pub variant_of: Option<&'static str>,
    pt: &'static str,
    es: &'static str,
    en: &'static str,
}

impl Spec {
    /// O código do interruptor deste aviso nas configurações da comunidade.
    pub fn switch(&self) -> &'static str {
        self.variant_of.unwrap_or(self.code)
    }

    pub const fn text(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::Pt => self.pt,
            Locale::Es => self.es,
            Locale::En => self.en,
        }
    }
}

const fn spec(
    code: &'static str,
    default_on: bool,
    to: To,
    pt: &'static str,
    es: &'static str,
    en: &'static str,
) -> Spec {
    Spec {
        code,
        default_on,
        to,
        merge: false,
        variant_of: None,
        pt,
        es,
        en,
    }
}

pub const CATALOG: &[Spec] = &[
    spec(
        "check_in.opened",
        true,
        To::Nobody,
        "O check-in de **{tournament}** abriu. Faça o seu para jogar.\n{link}",
        "El check-in de **{tournament}** está abierto. Haz el tuyo para jugar.\n{link}",
        "Check-in for **{tournament}** is open. Check in to play.\n{link}",
    ),
    spec(
        "tournament.started",
        true,
        To::Nobody,
        "**{tournament}** começou. A chave está aqui: {link}",
        "**{tournament}** empezó. La llave está aquí: {link}",
        "**{tournament}** has started. The bracket is here: {link}",
    ),
    spec(
        "stage.check_in_opened",
        true,
        To::Nobody,
        "O check-in da fase {stage} de **{tournament}** abriu. Confirme a presença para jogar.\n{link}",
        "El check-in de la fase {stage} de **{tournament}** está abierto. Confirma tu presencia para jugar.\n{link}",
        "Check-in for stage {stage} of **{tournament}** is open. Confirm your attendance to play.\n{link}",
    ),
    spec(
        "stage.started",
        true,
        To::Nobody,
        "A fase {stage} de **{tournament}** começou. A chave está aqui: {link}",
        "La fase {stage} de **{tournament}** empezó. La llave está aquí: {link}",
        "Stage {stage} of **{tournament}** has started. The bracket is here: {link}",
    ),
    Spec {
        merge: true,
        ..spec(
            "match.ready",
            true,
            To::Players,
            "Série pronta em **{tournament}** ({match}): {to}\n{link}",
            "Serie lista en **{tournament}** ({match}): {to}\n{link}",
            "Match ready in **{tournament}** ({match}): {to}\n{link}",
        )
    },
    spec(
        "match.opponent_ready",
        true,
        To::Players,
        "{to}: {opponent} está pronto para o veto da série {match} de **{tournament}** e espera você.\n{link}",
        "{to}: {opponent} está listo para el veto de la serie {match} de **{tournament}** y te espera.\n{link}",
        "{to}: {opponent} is ready for the veto of match {match} in **{tournament}** and is waiting for you.\n{link}",
    ),
    // Desligado numa configuração nova: quem clicou em "Pronto" já está na
    // página; serve mais para o começo forçado pela organização.
    Spec {
        merge: true,
        ..spec(
            "match.veto_started",
            false,
            To::Players,
            "O veto da série {match} de **{tournament}** começou: {to}\n{link}",
            "Empezó el veto de la serie {match} de **{tournament}**: {to}\n{link}",
            "The veto for match {match} in **{tournament}** has started: {to}\n{link}",
        )
    },
    spec(
        "tournament.tie_pending",
        true,
        To::Staff,
        "{to} **{tournament}** terminou as séries com empate na classificação. A organização precisa decidir a ordem.\n{link}",
        "{to} **{tournament}** terminó las series con empate en la clasificación. La organización debe decidir el orden.\n{link}",
        "{to} **{tournament}** finished its matches with a tie in the standings. The organizers need to decide the order.\n{link}",
    ),
    // O time sem nome vem com o apelido do capitão.
    spec(
        "team.shorthanded",
        true,
        To::Staff,
        "{to} O time {team} de **{tournament}** está com menos jogadores que o tamanho. Ponha um reserva ou mantenha o time assim.\n{link}",
        "{to} El equipo {team} de **{tournament}** tiene menos jugadores que el tamaño. Pon un suplente o mantén el equipo así.\n{link}",
        "{to} Team {team} in **{tournament}** has fewer players than the team size. Bring in a substitute or keep the team as is.\n{link}",
    ),
    spec(
        "tournament.player_withdrew",
        true,
        To::Staff,
        "{to} {player} desistiu de **{tournament}**. As séries que faltavam viram W.O.\n{link}",
        "{to} {player} abandonó **{tournament}**. Las series que faltaban pasan a W.O.\n{link}",
        "{to} {player} withdrew from **{tournament}**. The remaining matches become walkovers.\n{link}",
    ),
    // O capitão desistiu pelo time: sai pelo interruptor da desistência do
    // jogador. O time sem nome vem com o apelido do capitão.
    Spec {
        variant_of: Some("tournament.player_withdrew"),
        ..spec(
            "tournament.team_withdrew",
            true,
            To::Staff,
            "{to} {captain} desistiu de **{tournament}** pelo time inteiro ({team}). As séries que faltavam ao time viram W.O.\n{link}",
            "{to} {captain} abandonó **{tournament}** por todo el equipo ({team}). Las series que le faltaban al equipo pasan a W.O.\n{link}",
            "{to} {captain} withdrew the whole team ({team}) from **{tournament}**. The team's remaining matches become walkovers.\n{link}",
        )
    },
    // Um jogador saiu do time pelo site (TDM): também pelo interruptor da
    // desistência. O time segue desfalcado.
    Spec {
        variant_of: Some("tournament.player_withdrew"),
        ..spec(
            "tournament.player_left_team",
            true,
            To::Staff,
            "{to} {player} saiu do time {team} e de **{tournament}**. O time segue desfalcado.\n{link}",
            "{to} {player} dejó el equipo {team} y **{tournament}**. El equipo sigue incompleto.\n{link}",
            "{to} {player} left the team {team} and **{tournament}**. The team plays on short-handed.\n{link}",
        )
    },
    spec(
        "match.game_contested",
        true,
        To::Staff,
        "{to} {player} contestou a partida {game} da série {match} de **{tournament}**. A organização precisa resolver.\n{link}",
        "{to} {player} impugnó la partida {game} de la serie {match} de **{tournament}**. La organización debe resolverla.\n{link}",
        "{to} {player} contested game {game} of match {match} in **{tournament}**. The organizers need to resolve it.\n{link}",
    ),
    spec(
        "match.contest_received",
        true,
        To::Players,
        "{to}: {player} contestou a partida {game} da série {match} de **{tournament}**. Você pode aceitar e corrigir o placar.\n{link}",
        "{to}: {player} impugnó la partida {game} de la serie {match} de **{tournament}**. Puedes aceptar y corregir el marcador.\n{link}",
        "{to}: {player} contested game {game} of match {match} in **{tournament}**. You can accept and fix the score.\n{link}",
    ),
    spec(
        "tournament.finished",
        true,
        To::Nobody,
        "**{tournament}** terminou. Pódio:\n{podium}\n{link}",
        "**{tournament}** terminó. Podio:\n{podium}\n{link}",
        "**{tournament}** has finished. Podium:\n{podium}\n{link}",
    ),
    spec(
        "match.series_decided",
        false,
        To::Nobody,
        "**{tournament}**, série {match}: {winner} venceu {loser}{score_part}.\n{link}",
        "**{tournament}**, serie {match}: {winner} venció a {loser}{score_part}.\n{link}",
        "**{tournament}**, match {match}: {winner} beat {loser}{score_part}.\n{link}",
    ),
    // A série par empatada: quem ligou o resultado de cada série quer saber dela
    // também.
    Spec {
        variant_of: Some("match.series_decided"),
        ..spec(
            "match.series_drawn",
            false,
            To::Nobody,
            "**{tournament}**, série {match}: {side_a} e {side_b} empataram{score_part}.\n{link}",
            "**{tournament}**, serie {match}: {side_a} y {side_b} empataron{score_part}.\n{link}",
            "**{tournament}**, match {match}: {side_a} and {side_b} tied{score_part}.\n{link}",
        )
    },
];

pub fn find(code: &str) -> Option<&'static Spec> {
    CATALOG.iter().find(|s| s.code == code)
}

/// A mensagem do botão "Enviar teste".
pub const fn test_text(locale: Locale) -> &'static str {
    match locale {
        Locale::Pt => {
            "Teste de **{community}**. Os avisos da comunidade vão chegar neste canal.\n{link}"
        }
        Locale::Es => {
            "Prueba de **{community}**. Los avisos de la comunidad llegarán a este canal.\n{link}"
        }
        Locale::En => {
            "Test from **{community}**. The community's notices will arrive in this channel.\n{link}"
        }
    }
}

/// Monta o texto de `template`: `{nome}` vira o valor de `extra` ou o
/// parâmetro de `params` (texto ou número); o que não existe fica vazio.
pub fn render(template: &str, params: &Value, extra: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len() + 64);
    let mut rest = template;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('}') {
            Some(end) => {
                out.push_str(&value(&after[..end], params, extra));
                rest = &after[end + 1..];
            }
            None => {
                out.push('{');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out.trim().to_owned()
}

fn value(name: &str, params: &Value, extra: &[(&str, String)]) -> String {
    if let Some((_, v)) = extra.iter().find(|(k, _)| *k == name) {
        return v.clone();
    }
    match params.get(name) {
        Some(Value::String(s)) => escape(s),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::Array(items)) => items.iter().map(line).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    }
}

/// Um item de lista: `{rank, player}` vira `1. Ana`.
fn line(item: &Value) -> String {
    match (item.get("rank"), item.get("player")) {
        (Some(Value::Number(rank)), Some(Value::String(player))) => {
            format!("{rank}. {}", escape(player))
        }
        _ => String::new(),
    }
}

/// Texto que alguém escolheu (apelido, nome de torneio) não vira formatação
/// nem menção na mensagem: os caracteres do Markdown do Discord e o `@`
/// ganham uma barra. (O `allowed_mentions` já impede qualquer menção que não
/// seja a que a API pôs; isto evita que o texto tente.)
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(
            c,
            '*' | '_' | '`' | '~' | '|' | '>' | '\\' | '@' | '<' | '#' | '['
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn fills_params_and_extras() {
        let params = json!({ "tournament": "Copa", "game": 2, "ignored": null });
        let extra = [("link", "L".to_owned())];
        let text = render("{tournament} g{game} {nope}|{link}", &params, &extra);
        assert_eq!(text, "Copa g2 |L");
        assert_eq!(render("sem {chave", &params, &[]), "sem {chave");
        assert_eq!(render("  {to} x", &params, &[("to", String::new())]), "x");
    }

    #[test]
    fn extras_win_over_params() {
        let params = json!({ "tournament": "Copa" });
        let extra = [("tournament", "Taza".to_owned())];
        assert_eq!(render("{tournament}", &params, &extra), "Taza");
    }

    #[test]
    fn a_podium_is_one_line_per_place() {
        let params = json!({ "podium": [
            { "rank": 1, "player": "Ana" }, { "rank": 2, "player": "Bia" }
        ] });
        assert_eq!(render("{podium}", &params, &[]), "1. Ana\n2. Bia");
    }

    #[test]
    fn user_text_cannot_format_or_mention() {
        assert_eq!(
            escape("@everyone **x** <@1>"),
            "\\@everyone \\*\\*x\\*\\* \\<\\@1\\>"
        );
        assert_eq!(escape("Ana"), "Ana");
        let params = json!({ "player": "@here" });
        assert_eq!(render("{player}", &params, &[]), "\\@here");
    }

    #[test]
    fn the_draw_goes_by_the_switch_of_the_series_result() {
        let drawn = find("match.series_drawn").unwrap();
        assert_eq!(drawn.switch(), "match.series_decided");
        assert_eq!(find("match.ready").unwrap().switch(), "match.ready");
        let params = json!({
            "tournament": "Copa", "match": "2.1", "side_a": "Ana", "side_b": "Bia",
        });
        let extra = [
            ("score_part", " (1-1)".to_owned()),
            ("link", "L".to_owned()),
        ];
        assert_eq!(
            render(drawn.text(Locale::Pt), &params, &extra),
            "**Copa**, série 2.1: Ana e Bia empataram (1-1).\nL"
        );
        assert_eq!(
            render(drawn.text(Locale::Es), &params, &extra),
            "**Copa**, serie 2.1: Ana y Bia empataron (1-1).\nL"
        );
        assert_eq!(
            render(drawn.text(Locale::En), &params, &extra),
            "**Copa**, match 2.1: Ana and Bia tied (1-1).\nL"
        );
    }

    #[test]
    fn every_code_is_listed_once_with_every_language() {
        let mut codes: Vec<_> = CATALOG.iter().map(|s| s.code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), CATALOG.len());
        for s in CATALOG {
            let all = !s.pt.is_empty() && !s.es.is_empty() && !s.en.is_empty();
            assert!(all, "{}", s.code);
        }
    }
}
