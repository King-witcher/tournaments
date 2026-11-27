//! O link que a administração manda para pôr um email numa conta (a que ficou
//! sem jeito de entrar, como quando o Discord bloqueia o login), na forma de
//! `email_secrets.rs`, um vivo por conta: `email_grant_pending:{user_id}`, com o
//! `email` novo e o `before` (o email da conta quando o link saiu; vazio, sem
//! email), e `email_grant_link:{hash do token}`. Só o link vale: o código que a
//! família gera não vai no email, porque não há onde digitá-lo antes de o email
//! ser da conta.

use redis::RedisResult;

use super::email_secrets::Family;
use crate::shared::Redis;

const EMAIL_GRANT: Family = Family {
    record: "email_grant_pending",
    pointer: "email_grant_link",
};

/// Um email posto pela administração, que o link acabou de confirmar.
pub struct GrantedEmail {
    pub email: String,
    /// O email da conta quando o link saiu.
    pub before: Option<String>,
}

/// O token do link que põe `email` na conta `user_id`, que tem `before` agora.
/// Derruba o link anterior.
pub async fn create_email_grant(
    redis: &Redis,
    user_id: i64,
    email: &str,
    before: Option<&str>,
    ttl_secs: u64,
) -> RedisResult<String> {
    let fields = [("email", email), ("before", before.unwrap_or(""))];
    let secrets = EMAIL_GRANT
        .store(redis, &user_id.to_string(), &fields, ttl_secs)
        .await?;
    Ok(secrets.link)
}

/// Derruba o link da conta, se houver.
pub async fn cancel_email_grant(redis: &Redis, user_id: i64) -> RedisResult<()> {
    EMAIL_GRANT.cancel(redis, &user_id.to_string()).await
}

/// A conta e o email do link, que deixa de valer.
pub async fn take_email_grant(
    redis: &Redis,
    link: &str,
) -> RedisResult<Option<(i64, GrantedEmail)>> {
    Ok(EMAIL_GRANT
        .take_by_link(redis, link)
        .await?
        .and_then(|(user_id, mut fields)| {
            let before = fields.remove("before")?;
            Some((
                user_id.parse().ok()?,
                GrantedEmail {
                    email: fields.remove("email")?,
                    before: Some(before).filter(|before| !before.is_empty()),
                },
            ))
        }))
}
