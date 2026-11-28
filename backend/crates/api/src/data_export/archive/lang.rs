//! As palavras do ZIP em português, espanhol e inglês: os nomes das pastas e
//! dos arquivos (sem acento, para todo sistema extrair igual) e os valores
//! que o banco guarda como código (papel, situação, tipo de arquivo). É a
//! terceira exceção à regra de a API só devolver códigos, com os emails e os
//! avisos do Discord: o ZIP sai pronto daqui, sem passar pelo front. Os
//! textos seguem `web/messages/CLAUDE.md`.

use chrono::{DateTime, Utc};

use crate::shared::Locale;

/// O texto do idioma.
pub const fn t(l: Locale, pt: &'static str, es: &'static str, en: &'static str) -> &'static str {
    match l {
        Locale::Pt => pt,
        Locale::Es => es,
        Locale::En => en,
    }
}

/// O nome do arquivo baixado: `telefrag-meus-dados-2026-11-28.zip`.
pub fn zip_name(l: Locale, at: DateTime<Utc>) -> String {
    let words = t(l, "meus-dados", "mis-datos", "my-data");
    format!("telefrag-{words}-{}.zip", at.format("%Y-%m-%d"))
}

pub const fn readme_file(l: Locale) -> &'static str {
    t(l, "LEIA-ME.txt", "LEEME.txt", "README.txt")
}

pub const fn account_file(l: Locale) -> &'static str {
    t(l, "conta.txt", "cuenta.txt", "account.txt")
}

pub const fn json_file(l: Locale) -> &'static str {
    t(l, "dados.json", "datos.json", "data.json")
}

pub const fn sheets_dir(l: Locale) -> &'static str {
    t(l, "planilhas", "hojas-de-calculo", "spreadsheets")
}

pub const fn images_dir(l: Locale) -> &'static str {
    t(l, "imagens", "imagenes", "images")
}

/// O separador das colunas: o que o Excel do idioma espera ao abrir um CSV
/// com dois cliques (ponto e vírgula onde a vírgula é o separador decimal).
pub const fn separator(l: Locale) -> char {
    match l {
        Locale::Pt | Locale::Es => ';',
        Locale::En => ',',
    }
}

/// Data e hora no texto corrido: `2026-11-28 14:03 UTC`.
pub fn date(at: DateTime<Utc>) -> String {
    at.format("%Y-%m-%d %H:%M UTC").to_string()
}

pub const fn yes_no(l: Locale, value: bool) -> &'static str {
    if value {
        t(l, "Sim", "Sí", "Yes")
    } else {
        t(l, "Não", "No", "No")
    }
}

/// O nome do idioma, no próprio idioma.
pub fn language(code: &str) -> &str {
    match code {
        "pt" => "Português",
        "es" => "Español",
        "en" => "English",
        other => other,
    }
}

pub fn provider(code: &str) -> &str {
    match code {
        "discord" => "Discord",
        "google" => "Google",
        other => other,
    }
}

/// O papel na comunidade. Código desconhecido sai como está (aqui e nas
/// funções seguintes): um valor novo no banco não quebra a cópia.
pub fn role(l: Locale, code: &str) -> &str {
    match code {
        "owner" => t(l, "Dono", "Dueño", "Owner"),
        "organizer" => t(l, "Organizador", "Organizador", "Organizer"),
        "player" => t(l, "Jogador", "Jugador", "Player"),
        other => other,
    }
}

pub fn tournament_status(l: Locale, code: &str) -> &str {
    match code {
        "draft" => t(l, "Rascunho", "Borrador", "Draft"),
        "registration" => t(
            l,
            "Inscrições abertas",
            "Inscripciones abiertas",
            "Registration open",
        ),
        "check_in" => "Check-in",
        "in_progress" => t(l, "Em andamento", "En curso", "In progress"),
        "finished" => t(l, "Encerrado", "Finalizado", "Finished"),
        other => other,
    }
}

/// A situação de uma série ou de uma partida.
pub fn result_status(l: Locale, code: &str) -> &str {
    match code {
        "pending" => t(l, "Pendente", "Pendiente", "Pending"),
        "contested" => t(l, "Contestada", "Impugnada", "Disputed"),
        "confirmed" => t(l, "Confirmada", "Confirmada", "Confirmed"),
        other => other,
    }
}

pub const fn outcome(l: Locale, won: bool) -> &'static str {
    if won {
        t(l, "Vitória", "Victoria", "Win")
    } else {
        t(l, "Derrota", "Derrota", "Loss")
    }
}

pub fn ticket_status(l: Locale, code: &str) -> &str {
    match code {
        "open" => t(l, "Aberto", "Abierta", "Open"),
        "closed" => t(l, "Fechado", "Cerrada", "Closed"),
        other => other,
    }
}

pub fn theme(l: Locale, code: &str) -> &str {
    match code {
        "light" => t(l, "Claro", "Claro", "Light"),
        "dark" => t(l, "Escuro", "Oscuro", "Dark"),
        other => other,
    }
}

/// O tipo de um arquivo enviado (`upload_records.kind`).
pub fn upload_kind(l: Locale, code: &str) -> &str {
    match code {
        "avatar" => t(l, "Foto de perfil", "Foto de perfil", "Profile photo"),
        "logo" => t(
            l,
            "Logo da comunidade",
            "Logo de la comunidad",
            "Community logo",
        ),
        "tenant_cover" => t(
            l,
            "Capa da comunidade",
            "Portada de la comunidad",
            "Community cover",
        ),
        "tournament_cover" => t(
            l,
            "Capa do torneio",
            "Portada del torneo",
            "Tournament cover",
        ),
        "rules" => t(
            l,
            "Imagem das regras",
            "Imagen de las reglas",
            "Rules image",
        ),
        "screenshot" => t(l, "Captura de tela", "Captura de pantalla", "Screenshot"),
        "ticket" => t(
            l,
            "Imagem de chamado",
            "Imagen de solicitud",
            "Ticket image",
        ),
        "feedback" => t(
            l,
            "Imagem de feedback",
            "Imagen de comentarios",
            "Feedback image",
        ),
        other => other,
    }
}

/// Uma ação da conta (`account.*` do registro de auditoria), como a página
/// Atividade a chama; o método e o provedor vão na coluna de detalhes.
pub fn account_action(l: Locale, code: &str) -> &str {
    match code {
        "account.created" => t(l, "Conta criada", "Cuenta creada", "Account created"),
        "account.signed_in" => t(l, "Entrada na conta", "Entrada a la cuenta", "Signed in"),
        "account.sign_in_failed" => t(
            l,
            "Tentativa de entrar com senha errada",
            "Intento de entrar con contraseña incorrecta",
            "Sign-in attempt with wrong password",
        ),
        "account.session_revoked" => t(l, "Sessão encerrada", "Sesión cerrada", "Session ended"),
        "account.password_set" => t(l, "Senha criada", "Contraseña creada", "Password created"),
        "account.password_changed" => t(
            l,
            "Senha trocada",
            "Contraseña cambiada",
            "Password changed",
        ),
        "account.password_removed" => t(
            l,
            "Senha removida",
            "Contraseña quitada",
            "Password removed",
        ),
        "account.email_changed" => t(l, "Email alterado", "Email cambiado", "Email changed"),
        "account.identity_linked" => t(l, "Login vinculado", "Acceso vinculado", "Login linked"),
        "account.identity_unlinked" => t(
            l,
            "Login desvinculado",
            "Acceso desvinculado",
            "Login unlinked",
        ),
        "account.profile_changed" => {
            t(l, "Perfil alterado", "Perfil modificado", "Profile changed")
        }
        "account.data_exported" => t(
            l,
            "Cópia dos dados baixada",
            "Copia de los datos descargada",
            "Data copy downloaded",
        ),
        "account.deletion_scheduled" => t(
            l,
            "Exclusão da conta agendada",
            "Eliminación de la cuenta programada",
            "Account deletion scheduled",
        ),
        "account.deletion_cancelled" => t(
            l,
            "Exclusão da conta cancelada",
            "Eliminación de la cuenta cancelada",
            "Account deletion canceled",
        ),
        "account.deleted" => t(l, "Conta excluída", "Cuenta eliminada", "Account deleted"),
        other => other,
    }
}

/// O que a pessoa fez numa série (`match_events.kind`).
pub fn match_event(l: Locale, code: &str) -> &str {
    match code {
        "reported" => t(
            l,
            "Resultado enviado",
            "Resultado enviado",
            "Result reported",
        ),
        "confirmed" => t(
            l,
            "Resultado confirmado",
            "Resultado confirmado",
            "Result confirmed",
        ),
        "auto_confirmed" => t(
            l,
            "Confirmada pelo fim do prazo",
            "Confirmada al terminar el plazo",
            "Confirmed when the deadline passed",
        ),
        "contested" => t(
            l,
            "Resultado contestado",
            "Resultado impugnado",
            "Result disputed",
        ),
        "resolved" => t(
            l,
            "Contestação resolvida",
            "Impugnación resuelta",
            "Dispute resolved",
        ),
        "entered" => t(
            l,
            "Resultado lançado",
            "Resultado cargado",
            "Result entered",
        ),
        "corrected" => t(
            l,
            "Resultado corrigido",
            "Resultado corregido",
            "Result corrected",
        ),
        "walkover" => "W.O.",
        "auto_walkover" => t(
            l,
            "W.O. automático",
            "W.O. automático",
            "Automatic walkover",
        ),
        "voided" => t(l, "Partida anulada", "Partida anulada", "Game voided"),
        "replay" => t(
            l,
            "Partida anulada para jogar de novo",
            "Partida anulada para jugarla de nuevo",
            "Game voided to be replayed",
        ),
        "decided" => t(l, "Série decidida", "Serie decidida", "Match decided"),
        "reopened" => t(l, "Série reaberta", "Serie reabierta", "Match reopened"),
        other => other,
    }
}

/// Um passo do veto (`match_veto_events.kind`).
pub fn veto_step(l: Locale, code: &str) -> &str {
    match code {
        "ready" => t(l, "Pronto", "Listo", "Ready"),
        "unready" => t(l, "Pronto desfeito", "Listo deshecho", "Ready undone"),
        "begin" => t(l, "Início do veto", "Inicio del veto", "Veto started"),
        "game" => t(
            l,
            "Início da partida seguinte",
            "Inicio de la partida siguiente",
            "Next game started",
        ),
        "ban" => "Ban",
        "pick" => t(l, "Escolha", "Elección", "Pick"),
        "vote" => t(l, "Voto", "Voto", "Vote"),
        "undo" => t(
            l,
            "Último passo desfeito",
            "Último paso deshecho",
            "Last step undone",
        ),
        "undo_request" => t(
            l,
            "Pedido para desfazer o último passo",
            "Pedido de deshacer el último paso",
            "Request to undo the last step",
        ),
        "undo_declined" => t(
            l,
            "Recusa de desfazer",
            "Rechazo de deshacer",
            "Undo declined",
        ),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zip_is_named_by_the_account_language_and_the_utc_day() {
        let at = "2026-11-28T23:30:00Z".parse().unwrap();
        assert_eq!(
            zip_name(Locale::Pt, at),
            "telefrag-meus-dados-2026-11-28.zip"
        );
        assert_eq!(
            zip_name(Locale::Es, at),
            "telefrag-mis-datos-2026-11-28.zip"
        );
        assert_eq!(zip_name(Locale::En, at), "telefrag-my-data-2026-11-28.zip");
    }

    #[test]
    fn unknown_codes_come_out_as_they_are() {
        assert_eq!(role(Locale::Pt, "owner"), "Dono");
        assert_eq!(role(Locale::Pt, "novo_papel"), "novo_papel");
        assert_eq!(account_action(Locale::En, "account.signed_in"), "Signed in");
        assert_eq!(account_action(Locale::En, "account.new"), "account.new");
    }
}
