//! Contas por criar de quem entrou por um provedor (Discord, Google) que ainda
//! não tinha conta: `provider_signup:{hash do token}` guarda, em JSON, quem o
//! provedor disse que entrou, pelo prazo de aceitar os Termos de uso. Criar a
//! conta o consome (`GETDEL`): o token vale uma vez. Nada vai para o banco
//! antes do aceite, e quem desiste some sozinho com o TTL.

use redis::{Cmd, RedisResult};
use serde::{Deserialize, Serialize};

use crate::{
    auth::{db::ExternalLogin, provider::Provider},
    shared::{
        Redis,
        token::{hash_token, hex, random_secret},
    },
};

#[derive(Serialize, Deserialize)]
struct Stored {
    provider: String,
    id: String,
    display_name: String,
    avatar_url: Option<String>,
    account: String,
}

fn signup_key(redis: &Redis, token: &str) -> String {
    redis.key(format_args!("provider_signup:{}", hex(&hash_token(token))))
}

/// Guarda quem entrou por `ttl_secs` e devolve o token que cria a conta.
pub async fn store_provider_signup(
    redis: &Redis,
    login: &ExternalLogin,
    ttl_secs: u64,
) -> RedisResult<String> {
    let stored = Stored {
        provider: login.provider.as_str().to_owned(),
        id: login.id.clone(),
        display_name: login.display_name.clone(),
        avatar_url: login.avatar_url.clone(),
        account: login.account.clone(),
    };
    let json = serde_json::to_string(&stored).expect("texto vira JSON");
    let token = random_secret();
    redis
        .query::<()>(&Cmd::set_ex(signup_key(redis, &token), json, ttl_secs))
        .await?;
    Ok(token)
}

/// Quem entrou com este token, que deixa de valer; `None` se expirou, já foi
/// usado ou nunca existiu.
pub async fn take_provider_signup(
    redis: &Redis,
    token: &str,
) -> RedisResult<Option<ExternalLogin>> {
    let json: Option<String> = redis.query(&Cmd::get_del(signup_key(redis, token))).await?;
    Ok(json
        .and_then(|json| serde_json::from_str::<Stored>(&json).ok())
        .and_then(|stored| {
            let provider = match stored.provider.as_str() {
                "discord" => Provider::Discord,
                "google" => Provider::Google,
                _ => return None,
            };
            Some(ExternalLogin {
                provider,
                id: stored.id,
                display_name: stored.display_name,
                avatar_url: stored.avatar_url,
                account: stored.account,
            })
        }))
}
