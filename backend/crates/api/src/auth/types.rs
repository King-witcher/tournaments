use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{auth::CurrentUser, shared::Locale};

/// Abrir o OAuth de um provedor para ligá-lo à conta logada, com o que o
/// navegador gerou e guardou na aba. Para entrar, o front monta a URL de
/// autorização sozinho, com o client id público, e não passa por aqui.
#[derive(Deserialize, ToSchema)]
pub struct OAuthStart {
    /// O que o provedor devolve ao callback, para o front conferir que a volta
    /// é do fluxo desta aba: 22 a 128 caracteres de `A-Z a-z 0-9 - . _ ~`.
    pub state: String,
    /// `BASE64URL(SHA-256(code_verifier))`, sem `=` (43 caracteres): o
    /// método é sempre `S256`.
    pub code_challenge: String,
    /// Senha atual: obrigatória se a conta tem senha.
    pub current_password: Option<String>,
}

/// A autorização no provedor, para onde o navegador vai.
#[derive(Serialize, ToSchema)]
pub struct OAuthRedirect {
    pub url: String,
}

/// Se a API está sem chamar o Discord depois de um 429 (em produção, o IP de
/// saída bloqueado).
#[derive(Serialize, ToSchema)]
pub struct DiscordStatus {
    pub unstable: bool,
    /// Segundos até a API voltar a tentar; 0 quando `unstable` é falso.
    pub retry_after_secs: u32,
}

/// O code que o provedor mandou ao callback do front, com o verifier da aba.
#[derive(Deserialize, ToSchema)]
pub struct OAuthCode {
    pub code: String,
    /// O verifier do challenge que foi na autorização: 43 a 128 caracteres de
    /// `A-Z a-z 0-9 - . _ ~`.
    pub code_verifier: String,
}

/// O que o próprio usuário muda na conta.
#[derive(Deserialize, ToSchema)]
pub struct UpdateMe {
    /// Nome exibido: 1 a 32 caracteres, uma linha; espaços nas pontas são
    /// removidos. Não muda os apelidos nas comunidades.
    #[schema(example = "Rapha")]
    pub display_name: String,
}

#[derive(Deserialize, ToSchema)]
pub struct Credentials {
    /// O email da conta, escrito de qualquer jeito que dê na forma canônica
    /// (maiúsculas, `+etiqueta`, pontos no Gmail).
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
    /// 8 a 128 caracteres.
    pub password: String,
}

/// Senha para a conta logada, que ainda não tem.
#[derive(Deserialize, ToSchema)]
pub struct NewPassword {
    /// 8 a 128 caracteres.
    pub password: String,
}

/// Cadastro com senha: a conta só é criada quando o link do email é aberto.
#[derive(Deserialize, ToSchema)]
pub struct Signup {
    /// Nome exibido: 1 a 32 caracteres, uma linha; espaços nas pontas são
    /// removidos. Não precisa ser único.
    #[schema(example = "Rapha")]
    pub display_name: String,
    /// 8 a 128 caracteres.
    pub password: String,
    /// Gravado na forma canônica: minúsculo, sem `+etiqueta` e, no Gmail, sem
    /// pontos. Domínio descartável ou de apelidos é recusado.
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
    /// Idioma do email e da conta; sem ele, `pt`.
    pub locale: Option<Locale>,
    /// A pessoa marcou que tem a idade mínima e aceita os Termos de uso. Sem
    /// `true`, 422 `auth.terms_required`.
    #[serde(default)]
    pub accept_terms: bool,
}

/// A conta nova de quem entrou por um provedor que ainda não tinha conta.
#[derive(Deserialize, ToSchema)]
pub struct ProviderSignup {
    /// O `signup_token` que a entrada devolveu.
    pub signup_token: String,
    /// A pessoa marcou que tem a idade mínima e aceita os Termos de uso. Sem
    /// `true`, 422 `auth.terms_required`.
    #[serde(default)]
    pub accept_terms: bool,
}

/// A entrada por um provedor que ainda não tem conta aqui: a conta só nasce
/// com o aceite dos Termos de uso, em `POST /auth/signup/provider`.
#[derive(Serialize, ToSchema)]
pub struct ProviderSignupPending {
    /// Vale 10 minutos e uma vez.
    pub signup_token: String,
    /// O nome que a conta vai ter, como veio do provedor.
    #[schema(example = "Rapha")]
    pub display_name: String,
}

/// Para onde o link foi (ou iria, se a conta já existe).
#[derive(Serialize, ToSchema)]
pub struct EmailSent {
    /// O endereço na forma canônica, que é para onde o link vai.
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
}

/// O código do email de cadastro, digitado no lugar de abrir o link.
#[derive(Deserialize, ToSchema)]
pub struct SignupCode {
    /// O email do cadastro, como o pedido devolveu.
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
    /// 6 dígitos.
    #[schema(example = "042917")]
    pub code: String,
}

/// Token de um link mandado por email (cadastro, troca de email).
#[derive(Deserialize, ToSchema)]
pub struct LinkToken {
    pub token: String,
}

/// Pedido do link e do código para entrar por email.
#[derive(Deserialize, ToSchema)]
pub struct EmailLoginRequest {
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
}

/// A conta só entra pelo email?
#[derive(Serialize, ToSchema)]
pub struct EmailProofStatus {
    /// Mudar os logins da conta pede o código mandado ao email de agora: ela não
    /// tem senha nem provedor.
    pub needed: bool,
    /// Esta sessão digitou o código há pouco.
    pub proven: bool,
}

/// Entrar com o código do email.
#[derive(Deserialize, ToSchema)]
pub struct EmailLoginCode {
    /// O email do pedido, escrito de qualquer jeito que dê na forma canônica.
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
    /// 6 dígitos.
    #[schema(example = "042917")]
    pub code: String,
    /// Senha nova, de 8 a 128 caracteres: com ela, as outras sessões da conta
    /// são encerradas.
    pub password: Option<String>,
}

/// Entrar com o link do email.
#[derive(Deserialize, ToSchema)]
pub struct EmailLoginLink {
    /// Token do link do email.
    pub token: String,
    /// Senha nova, de 8 a 128 caracteres: com ela, as outras sessões da conta
    /// são encerradas.
    pub password: Option<String>,
}

/// O código de um email mandado à conta logada: o da troca, ou o que prova o
/// email de agora.
#[derive(Deserialize, ToSchema)]
pub struct EmailCode {
    /// 6 dígitos.
    #[schema(example = "042917")]
    pub code: String,
}

#[derive(Deserialize, ToSchema)]
pub struct ChangeEmail {
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
    /// Senha atual: obrigatória se a conta tem senha.
    pub current_password: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct ChangePassword {
    pub current_password: String,
    /// Senha nova, de 8 a 128 caracteres. Trocar encerra as outras sessões da
    /// conta.
    pub password: String,
}

/// Desligar um provedor (Discord ou Google) da conta.
#[derive(Deserialize, ToSchema)]
pub struct UnlinkLogin {
    /// Senha atual: obrigatória se a conta tem senha.
    pub current_password: Option<String>,
}

#[derive(Deserialize, ToSchema)]
pub struct CurrentPassword {
    pub current_password: String,
}

/// Uma sessão aberta da conta.
#[derive(Serialize, ToSchema)]
pub struct SessionInfo {
    /// Identifica a sessão para encerrá-la; não serve para entrar.
    #[schema(example = "3f9a0c1b2d4e5f60")]
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    /// `User-Agent` do navegador que entrou, se veio.
    pub user_agent: Option<String>,
    /// É a sessão desta requisição.
    pub current: bool,
}

/// Pedido de exclusão da conta logada.
#[derive(Deserialize, ToSchema)]
pub struct ScheduleAccountDeletion {
    /// Senha atual: obrigatória se a conta tem senha.
    pub current_password: Option<String>,
}

/// A exclusão agendada da conta.
#[derive(Serialize, ToSchema)]
pub struct AccountDeletion {
    /// Quando a conta é anonimizada, se ninguém entrar nela antes.
    pub scheduled_for: DateTime<Utc>,
}

/// Quem acabou de entrar (login, cadastro confirmado, entrar por email).
#[derive(Serialize, ToSchema)]
pub struct SignedIn {
    #[serde(flatten)]
    pub user: CurrentUser,
    /// Entrar cancelou a exclusão da conta, que estava agendada.
    pub deletion_cancelled: bool,
}

/// Quem acabou de entrar por um provedor (Discord, Google).
#[derive(Serialize, ToSchema)]
pub struct OAuthSignedIn {
    #[serde(flatten)]
    pub signed_in: SignedIn,
    /// A conta nasceu agora (só em `POST /auth/signup/provider`): ela só entra
    /// por este provedor, e o front avisa para pôr um email.
    pub account_created: bool,
}

/// `{id}` de `/auth/sessions/{id}`.
#[derive(Deserialize)]
pub struct SessionPath {
    pub id: String,
}

/// Formas de login da conta. Sempre sobra pelo menos uma: o email confirmado
/// já conta.
#[derive(Serialize, ToSchema)]
pub struct LoginMethods {
    pub discord: bool,
    pub google: bool,
    /// Entra com o email e a senha.
    pub password: bool,
    /// Email confirmado, na forma canônica: entra com um código ou link mandado
    /// a ele. Toda conta com senha tem; só a conta sem senha pode ficar sem.
    pub email: Option<String>,
}
