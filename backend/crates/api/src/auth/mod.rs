//! Login com Discord e com Google (OAuth2), com email e senha e só com o email
//! (`email_login.rs`, que também recupera a senha), sessão em cookie e o
//! extractor `CurrentUser`. Email confirmado é um jeito de entrar: a conta liga
//! e desliga cada login, mas nunca fica sem nenhum, e com senha tem sempre email
//! (o banco também confere). Os provedores (`provider.rs`)
//! dividem o fluxo de `oauth.rs`, com PKCE gerado no navegador (o formato do
//! state, do verifier e do challenge em `pkce.rs`); o que é de cada um fica em
//! `discord.rs` e `google.rs`. `GET /auth/discord/status` diz se a saída para o
//! Discord está em pausa por um 429 (o botão de entrar avisa). O cadastro com senha exige email e só cria a
//! conta quando o link é aberto ou o código do mesmo email é digitado
//! (`signup.rs`). Toda conta criada pela pessoa nasce com os Termos de uso aceitos: no pedido do
//! cadastro com senha e, para quem entra por um provedor que ainda não tem
//! conta, num passo depois da volta dele (`provider_signup.rs`). Entrar por
//! email e a troca de email (`email_change.rs`) também
//! aceitam os dois, com os textos em `emails/`. Na conta que só entra pelo email,
//! mudar os logins pede antes o código mandado a ele (`email_proof.rs`). A
//! administração põe um email na conta mandando a ele um link que, aberto,
//! grava o email e entra (`email_grant.rs`), e cria conta com email e senha sem
//! mandar nada ao email, que já nasce confirmado (`admin_signup.rs`). O que
//! manda email por pedido da pessoa conta por IP e, com login, por conta
//! (`Mail::limit_ip`, `Mail::limit_account`). Toda mudança de
//! login ou de email manda um aviso ao email da conta (`notify.rs`). Sessões
//! ficam em memória, com cópia no Redis para sobreviver a um boot
//! (`session_store.rs`), e os erros de senha, só em memória (`attempts.rs`);
//! cadastros por confirmar, links e códigos, no Redis (`kv/`); contas, logins e
//! email, no banco (`db/`).
//! O superadmin vê o site como outra conta, só vendo ou também agindo, na
//! própria sessão (`impersonation.rs`: começar, voltar e o middleware que
//! recusa o que o modo não deixa e marca o registro de auditoria).
//! Excluir a conta (`deletion.rs`) agenda para 7 dias, e entrar de novo antes
//! (por qualquer login) cancela; na data, `members` a tira
//! das comunidades e daqui sai a anonimização.
//! Cada mudança da conta vai ao registro de auditoria (`account.*`, pelo
//! `audit`) na transação dela, com o IP e o navegador do pedido
//! (`account_audit.rs`, também usado pela foto de perfil em `images`); toda
//! entrada passa por `credentials::start_session`, que grava a entrada, o
//! cancelamento da exclusão e o que veio junto (conta nova, senha, email)
//! numa ida. A senha errada grava só na conta que existe.

mod account_audit;
mod admin_signup;
mod attempts;
mod avatar;
mod credentials;
mod current_user;
mod db;
mod deletion;
mod discord;
mod email_change;
mod email_grant;
mod email_login;
mod email_proof;
mod emails;
mod google;
mod handlers;
mod impersonation;
mod kv;
mod notify;
mod oauth;
mod password;
mod pkce;
mod provider;
mod provider_signup;
mod session;
mod session_store;
mod signup;
mod super_admin;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use account_audit::AccountAudit;
pub use admin_signup::{AdminSignup, create_account_by_admin};
pub use avatar::{resolve_avatar, resolve_avatars};
pub use current_user::{CurrentUser, ImpersonationInfo, UserRow};
pub use db::{
    anonymize as anonymize_account, due_deletions as due_account_deletions,
    lock_due_deletion as lock_due_account_deletion,
};
pub use deletion::{end_all_sessions, remind_due_deletions as remind_due_account_deletions};
pub use discord::{DiscordApi, DiscordLimit, DiscordUser, HttpDiscord, discord_gate};
pub use email_grant::grant_email;
pub use google::{GoogleApi, GoogleUser, HttpGoogle};
pub use handlers::open_sessions;
pub use impersonation::{IMPERSONATION_MINUTES, impersonate, impersonation_guard};
pub use session::{AuthSettings, OAuthClient};
pub use session_store::SessionStore;
pub use super_admin::SuperAdmin;
pub use types::SessionInfo;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(oauth::discord_status))
        .routes(routes!(oauth::discord_authorize))
        .routes(routes!(oauth::discord_login))
        .routes(routes!(oauth::discord_link))
        .routes(routes!(oauth::unlink_discord))
        .routes(routes!(oauth::google_authorize))
        .routes(routes!(oauth::google_login))
        .routes(routes!(oauth::google_link))
        .routes(routes!(oauth::unlink_google))
        .routes(routes!(signup::signup))
        .routes(routes!(signup::confirm_signup))
        .routes(routes!(signup::confirm_signup_code))
        .routes(routes!(provider_signup::provider_signup))
        .routes(routes!(credentials::login))
        .routes(routes!(
            credentials::create_password,
            credentials::change_password,
            credentials::remove_password
        ))
        .routes(routes!(email_login::request_email_login))
        .routes(routes!(email_login::email_login_by_link))
        .routes(routes!(email_login::email_login_by_code))
        .routes(routes!(
            email_change::change_email,
            email_change::remove_email
        ))
        .routes(routes!(email_change::confirm_email))
        .routes(routes!(email_change::confirm_email_by_code))
        .routes(routes!(email_grant::confirm_email_grant))
        .routes(routes!(
            email_proof::email_proof_status,
            email_proof::request_email_proof
        ))
        .routes(routes!(email_proof::confirm_email_proof))
        .routes(routes!(handlers::me, handlers::update_me))
        .routes(routes!(handlers::logins))
        .routes(routes!(handlers::logout))
        .routes(routes!(handlers::clear_expired_session))
        .routes(routes!(handlers::sessions, handlers::end_other_sessions))
        .routes(routes!(handlers::end_session))
        .routes(routes!(impersonation::end_impersonation))
        .routes(routes!(deletion::schedule_account_deletion))
}
