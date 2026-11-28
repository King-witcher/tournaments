//! Testes de `auth`, um arquivo por assunto. Aqui ficam o Discord e o Google
//! falsos, o OAuth com o PKCE de teste e os helpers que leem cookies, que os
//! outros domínios não precisam.

mod admin_signup;
mod deletion;
mod discord;
mod email;
mod email_grant;
mod email_login;
mod email_proof;
mod google;
mod impersonation;
mod ip_limit;
mod link;
mod notices;
mod password;
mod profile;
mod sessions;
mod signup;
mod signup_code;

use std::sync::Arc;

use api::{
    AppState,
    auth::{AuthSettings, DiscordApi, DiscordUser, GoogleApi, GoogleUser, OAuthClient},
    mail::Email,
    shared::{
        Redis, Refused,
        token::{hash_token, hex},
    },
};
use async_trait::async_trait;
use axum::{
    Router,
    body::Body,
    http::{Method, Request, Response, StatusCode, header},
};
use http_body_util::BodyExt;
use redis::Cmd;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::common::{User, WEB, app_from, link_token, mailbox, redis, state};

/// Os provedores voltam para a página de callback do front.
const REDIRECT: &str = "http://localhost:4001/auth/discord/callback";
const GOOGLE_REDIRECT: &str = "http://localhost:4001/auth/google/callback";

/// O par do apêndice B da RFC 7636: o verifier e o challenge S256 dele.
pub(crate) const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
pub(crate) const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
/// Outro verifier bem formado, que não é o do `CHALLENGE`.
const OTHER_VERIFIER: &str = "outro-verifier-de-outra-aba-com-43-caracter";
pub(crate) const STATE: &str = "state-da-aba-com-mais-de-128-bits";

struct FakeGoogle {
    user: Option<GoogleUser>,
}

#[async_trait]
impl GoogleApi for FakeGoogle {
    async fn fetch_user(
        &self,
        _code: &str,
        code_verifier: &str,
        redirect_uri: &str,
    ) -> anyhow::Result<GoogleUser> {
        assert_eq!(redirect_uri, GOOGLE_REDIRECT);
        // Como o Google: o code só sai com o verifier do challenge.
        anyhow::ensure!(code_verifier == VERIFIER, "verifier de outro challenge");
        self.user
            .clone()
            .ok_or_else(|| anyhow::anyhow!("falha simulada"))
    }
}

struct FakeDiscord {
    user: Option<DiscordUser>,
}

/// O Discord atrás de uma saída fechada: nenhuma chamada sai.
struct GatedDiscord(Refused);

#[async_trait]
impl DiscordApi for GatedDiscord {
    async fn exchange_code(&self, _: &str, _: &str, _: &str) -> anyhow::Result<String> {
        Err(self.0.into())
    }

    async fn fetch_user(&self, _: &str) -> anyhow::Result<DiscordUser> {
        Err(self.0.into())
    }

    fn paused_for(&self) -> Option<std::time::Duration> {
        match self.0 {
            Refused::Paused { retry_after } => Some(retry_after),
            Refused::Busy { .. } => None,
        }
    }
}

#[async_trait]
impl DiscordApi for FakeDiscord {
    async fn exchange_code(
        &self,
        code: &str,
        code_verifier: &str,
        redirect_uri: &str,
    ) -> anyhow::Result<String> {
        assert_eq!(redirect_uri, REDIRECT);
        // Como o Discord: o code só sai com o verifier do challenge.
        anyhow::ensure!(code_verifier == VERIFIER, "verifier de outro challenge");
        anyhow::ensure!(self.user.is_some(), "falha simulada");
        Ok(format!("token-{code}"))
    }

    async fn fetch_user(&self, _access_token: &str) -> anyhow::Result<DiscordUser> {
        self.user.clone().ok_or_else(|| anyhow::anyhow!("falha"))
    }
}

/// Usuário do Discord de id `123`.
pub(crate) fn discord_user(avatar: Option<&str>) -> DiscordUser {
    DiscordUser {
        id: "123".into(),
        username: "quaker".into(),
        global_name: Some("Quaker Global".into()),
        avatar: avatar.map(Into::into),
    }
}

/// Usuário do Google de id (`sub`) `g-1`.
pub(crate) fn google_user(name: &str) -> GoogleUser {
    GoogleUser {
        id: "g-1".into(),
        name: Some(name.into()),
    }
}

/// App cujo Discord responde com `user` (`None` simula falha); o Google, sem
/// usuário, sempre falha.
fn app(db: PgPool, user: Option<DiscordUser>, configured: bool) -> Router {
    providers_app(db, user, None, configured)
}

/// App cujo Discord está atrás de uma saída fechada.
fn gated_app(db: PgPool, refused: Refused) -> Router {
    let client = OAuthClient {
        client_id: "client-1".into(),
        redirect_uri: REDIRECT.into(),
    };
    app_from(AppState {
        discord: Arc::new(GatedDiscord(refused)),
        auth: Arc::new(AuthSettings {
            discord: Some(client),
            google: None,
            web_origin: WEB.into(),
            cookie_name: "session".into(),
            cookie_domain: None,
            cookie_secure: false,
        }),
        ..state(db)
    })
}

/// App com os dois provedores: cada um responde com o usuário dado (`None`
/// simula falha). `configured` liga os dois.
pub(crate) fn providers_app(
    db: PgPool,
    discord: Option<DiscordUser>,
    google: Option<GoogleUser>,
    configured: bool,
) -> Router {
    let client = |client_id: &str, redirect_uri: &str| {
        configured.then(|| OAuthClient {
            client_id: client_id.into(),
            redirect_uri: redirect_uri.into(),
        })
    };
    app_from(AppState {
        discord: Arc::new(FakeDiscord { user: discord }),
        google: Arc::new(FakeGoogle { user: google }),
        auth: Arc::new(AuthSettings {
            discord: client("client-1", REDIRECT),
            google: client("google-client", GOOGLE_REDIRECT),
            web_origin: WEB.into(),
            cookie_name: "session".into(),
            cookie_domain: None,
            cookie_secure: false,
        }),
        ..state(db)
    })
}

async fn send(app: &Router, req: Request<Body>) -> Response<Body> {
    app.clone().oneshot(req).await.unwrap()
}

fn get(uri: &str, cookie: Option<&str>) -> Request<Body> {
    let mut b = Request::get(uri);
    if let Some(c) = cookie {
        b = b.header(header::COOKIE, c);
    }
    b.body(Body::empty()).unwrap()
}

/// Set-Cookie completo (com atributos) do cookie de nome `name`.
fn set_cookie(res: &Response<Body>, name: &str) -> Option<String> {
    res.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().to_owned())
        .find(|c| c.starts_with(&format!("{name}=")))
}

/// Só `nome=valor` de um Set-Cookie.
fn pair(set_cookie: &str) -> String {
    set_cookie.split(';').next().unwrap().to_owned()
}

/// Chave no Redis da sessão do cookie `session=..`.
fn session_key(redis: &Redis, cookie: &str) -> String {
    let token = cookie.strip_prefix("session=").unwrap();
    redis.key(format_args!("session:{}", hex(&hash_token(token))))
}

async fn body_text(res: Response<Body>) -> String {
    String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

fn json_request(method: Method, uri: &str, cookie: Option<&str>, body: Value) -> Request<Body> {
    let mut req = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(c) = cookie {
        req = req.header(header::COOKIE, c);
    }
    req.body(Body::from(body.to_string())).unwrap()
}

/// Requisição JSON que também devolve o cookie `session=..` criado, se houver.
async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    body: Value,
) -> (StatusCode, Value, Option<String>) {
    let res = send(app, json_request(method, uri, cookie, body)).await;
    let status = res.status();
    let session = set_cookie(&res, "session").map(|c| pair(&c));
    let text = body_text(res).await;
    let json = if text.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&text).unwrap()
    };
    (status, json, session)
}

/// Email do cadastro de `name` nos helpers.
fn email_of(name: &str) -> String {
    format!("{}@example.com", name.to_lowercase())
}

/// Cria a conta pelo cadastro com senha (nome exibido `name`, email
/// `email_of(name)`, confirmado pelo link) e devolve o usuário com a sessão.
pub(crate) async fn signup(app: &Router, db: &PgPool, name: &str, password: &str) -> User {
    let email = email_of(name);
    let body =
        json!({ "accept_terms": true, "display_name": name, "password": password, "email": email });
    let (status, body, _) = send_json(app, Method::POST, "/auth/signup", None, body).await;
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    confirm_signup(app, &mailbox(db).next().await).await
}

/// Abre o link do email de cadastro e devolve a conta criada, com a sessão.
async fn confirm_signup(app: &Router, email: &Email) -> User {
    let token = link_token(email);
    let (status, body, session) = send_json(
        app,
        Method::POST,
        "/auth/signup/confirm",
        None,
        json!({ "token": token }),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    User {
        id: body["id"].as_i64().unwrap(),
        cookie: session.unwrap(),
    }
}

/// Liga um Discord à conta direto no banco.
pub(crate) async fn add_discord(db: &PgPool, user_id: i64) {
    sqlx::query!(
        "insert into user_identities (user_id, provider, provider_user_id) values ($1, 'discord', $2)",
        user_id,
        format!("discord-{user_id}")
    )
    .execute(db)
    .await
    .unwrap();
}

/// Grava o email da conta direto no banco, como se já tivesse confirmado.
pub(crate) async fn set_email(db: &PgPool, user_id: i64, email: &str) {
    sqlx::query!("update users set email = $2 where id = $1", user_id, email)
        .execute(db)
        .await
        .unwrap();
}

/// Quantas sessões a conta de `who` tem abertas.
async fn session_count(app: &Router, who: &User) -> usize {
    let (status, body) = crate::common::get(app, "/auth/sessions", who).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    body.as_array().unwrap().len()
}

/// Libera um envio novo para `address` antes das esperas entre envios.
pub(crate) async fn skip_cooldown(db: &PgPool, address: &str) {
    let redis = redis(db);
    for prefix in ["email_cooldown", "email_quiet_cooldown"] {
        let key = redis.key(format_args!("{prefix}:{address}"));
        redis.query::<()>(&Cmd::del(key)).await.unwrap();
    }
}

/// Abre o OAuth de `provider` (`discord` ou `google`) para ligar à conta da
/// `session`, com o state e o challenge de teste e, na conta com senha, a
/// atual (`password`). Devolve status e corpo (a URL da autorização). Para
/// entrar, o front vai direto ao provedor, sem passar pela API.
async fn authorize(
    app: &Router,
    provider: &str,
    session: Option<&str>,
    password: Option<&str>,
) -> (StatusCode, Value) {
    let body = json!({
        "state": STATE,
        "code_challenge": CHALLENGE,
        "current_password": password,
    });
    let uri = format!("/auth/{provider}/authorize");
    let (status, body, _) = send_json(app, Method::POST, &uri, session, body).await;
    (status, body)
}

/// O que o callback do front faz: manda o code com `verifier` para entrar
/// (`action` = `login`) ou ligar (`link`) com `provider`. Devolve status,
/// corpo e o cookie `session=..` criado, se houver.
async fn exchange(
    app: &Router,
    provider: &str,
    action: &str,
    session: Option<&str>,
    verifier: &str,
) -> (StatusCode, Value, Option<String>) {
    let body = json!({ "code": "abc", "code_verifier": verifier });
    let uri = format!("/auth/{provider}/{action}");
    send_json(app, Method::POST, &uri, session, body).await
}

/// Cria a conta de quem entrou por um provedor e ainda não tinha uma, com o
/// token que a entrada devolveu (`ProviderSignupPending`). Devolve status,
/// corpo e o cookie `session=..` criado, se houver.
pub(crate) async fn provider_signup(
    app: &Router,
    token: &Value,
    accept_terms: bool,
) -> (StatusCode, Value, Option<String>) {
    let body = json!({ "signup_token": token, "accept_terms": accept_terms });
    send_json(app, Method::POST, "/auth/signup/provider", None, body).await
}

/// Entra com `provider` como o front: se ele ainda não tem conta aqui (202),
/// aceita os Termos de uso e cria. Devolve o cookie `session=..` e o corpo de
/// quem entrou (`account_created` diz se a conta nasceu agora).
pub(crate) async fn enter(app: &Router, provider: &str) -> (String, Value) {
    let (status, body, session) = exchange(app, provider, "login", None, VERIFIER).await;
    if status == StatusCode::OK {
        return (session.unwrap(), body);
    }
    assert_eq!(status, StatusCode::ACCEPTED, "{body}");
    assert_eq!(session, None, "sem conta não há sessão");
    let (status, body, session) = provider_signup(app, &body["signup_token"], true).await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    (session.unwrap(), body)
}

/// Entra com o Discord; devolve o cookie `session=..` e o corpo.
async fn do_login(app: &Router) -> (String, Value) {
    enter(app, "discord").await
}

/// Liga `provider` à conta de `who`, como o front: abre o fluxo (com a senha
/// atual, se a conta tem) e manda o code. Devolve status e corpo da troca.
async fn link_provider(
    app: &Router,
    provider: &str,
    who: &User,
    password: Option<&str>,
) -> (StatusCode, Value) {
    let (status, body) = authorize(app, provider, Some(&who.cookie), password).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, body, session) =
        exchange(app, provider, "link", Some(&who.cookie), VERIFIER).await;
    assert_eq!(session, None, "ligar não cria sessão");
    (status, body)
}

/// Entra com o Google, já como `User`.
async fn google_login(app: &Router) -> User {
    let (cookie, body) = enter(app, "google").await;
    User {
        id: body["id"].as_i64().unwrap(),
        cookie,
    }
}
