//! O email que a administração manda para pôr um endereço numa conta: o link
//! abre a página com o botão de entrar, que grava o email e entra. Sem código:
//! antes de o email ser da conta, não há onde digitá-lo.

use super::{compose, page};
use crate::{
    mail::{Action, Content, Email},
    shared::Locale,
};

/// Validade do link: a administração combina com a pessoa por outro canal, e
/// ela pode só ver o email horas depois (escolha do usuário).
pub const EMAIL_GRANT_TTL_SECS: u64 = 24 * 60 * 60;

/// `name` é o nome exibido da conta, para a pessoa saber qual é.
pub fn email_grant(web: &str, locale: Locale, to: &str, token: &str, name: &str) -> Email {
    let url = format!("{}#{token}", page(web, locale, "/email/grant"));
    let content = match locale {
        Locale::Pt => Content {
            title: "Entre na sua conta".into(),
            paragraphs: vec![
                format!("A administração do site vai pôr este email na conta {name} quando você confirmar."),
                "Confirme pelo botão abaixo, que já entra na conta. Depois, você entra por este email quando quiser, com um código ou um link.".into(),
            ],
            code: None,
            alert: None,
            action: Action {
                label: "Confirmar e entrar".into(),
                url,
            },
            note: Some(
                "O link vale por 24 horas. Se você não pediu, ignore este email, e ele não entra em nenhuma conta."
                    .into(),
            ),
        },
        Locale::Es => Content {
            title: "Entra en tu cuenta".into(),
            paragraphs: vec![
                format!("La administración del sitio pondrá este email en la cuenta {name} cuando lo confirmes."),
                "Confirma con el botón de abajo, que ya entra en la cuenta. Después, entras con este email cuando quieras, con un código o un enlace.".into(),
            ],
            code: None,
            alert: None,
            action: Action {
                label: "Confirmar y entrar".into(),
                url,
            },
            note: Some(
                "El enlace vale por 24 horas. Si no lo pediste, ignora este email, y no entra en ninguna cuenta."
                    .into(),
            ),
        },
        Locale::En => Content {
            title: "Sign in to your account".into(),
            paragraphs: vec![
                format!("The site's administrators will add this email to the account {name} once you confirm."),
                "Confirm with the button below, which also signs you in. After that, you can sign in with this email whenever you want, with a code or a link.".into(),
            ],
            code: None,
            alert: None,
            action: Action {
                label: "Confirm and sign in".into(),
                url,
            },
            note: Some(
                "The link is valid for 24 hours. If you didn't ask for this, ignore this email, and it won't be added to any account."
                    .into(),
            ),
        },
    };
    compose(web, locale, to, content)
}
