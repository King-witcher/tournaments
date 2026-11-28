//! O que o domínio guarda no Redis, dividido por conceito: sessões (a cópia que
//! sobrevive a um boot), cadastros esperando a confirmação do email, link e código
//! que vão por email (entrar, trocar o email, provar o email de agora; o email
//! posto pela administração, em `grants.rs`), vínculos de provedor
//! autorizados e contas por criar de quem entrou por um provedor e ainda não
//! aceitou os Termos de uso. Dado que vale por um tempo e some sozinho (TTL).

mod email_secrets;
mod grants;
mod links;
mod oauth_links;
mod provider_signups;
mod sessions;
mod signups;

pub use grants::*;
pub use links::*;
pub use oauth_links::*;
pub use provider_signups::*;
pub use sessions::*;
pub use signups::*;
