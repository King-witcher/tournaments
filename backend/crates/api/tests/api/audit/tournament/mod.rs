//! Registro de auditoria do torneio, frente "tournament": o próprio torneio
//! (`settings`: criar, PATCH, capa fora, traduções, ciclo, exclusão), os
//! inscritos (`entries`), os times (`teams`) e o que a organização faz nas
//! séries e nas fases (`matches`). Cada teste lê o registro como a
//! organização o vê, filtrado pelo torneio.

mod entries;
mod matches;
mod settings;
mod teams;

use axum::{Router, http::StatusCode};
use serde_json::Value;

use crate::common::*;

/// O registro do torneio `slug` de `quake-br` como `who` o vê, todas as
/// páginas, do mais novo ao mais antigo.
pub async fn log(app: &Router, who: &User, slug: &str) -> Vec<Value> {
    let mut items = Vec::new();
    let mut uri = format!("/tenants/quake-br/audit?tournament={slug}");
    loop {
        let (status, page) = get(app, &uri, who).await;
        assert_eq!(status, StatusCode::OK, "{page}");
        items.extend(page["items"].as_array().unwrap().iter().cloned());
        match page["next_cursor"].as_str() {
            Some(cursor) => {
                uri = format!("/tenants/quake-br/audit?tournament={slug}&cursor={cursor}")
            }
            None => return items,
        }
    }
}

/// Os códigos das ações, do mais novo ao mais antigo.
pub fn codes(items: &[Value]) -> Vec<&str> {
    items
        .iter()
        .map(|i| i["action"].as_str().unwrap())
        .collect()
}

/// Os eventos com a ação `action`, do mais novo ao mais antigo.
pub fn all<'a>(items: &'a [Value], action: &str) -> Vec<&'a Value> {
    items.iter().filter(|i| i["action"] == action).collect()
}

/// O único evento com a ação `action`.
pub fn one<'a>(items: &'a [Value], action: &str) -> &'a Value {
    let found = all(items, action);
    assert_eq!(found.len(), 1, "{action} em {:?}", codes(items));
    found[0]
}

/// Quem agiu (`null` no sistema).
pub fn actor(item: &Value) -> &Value {
    &item["actor"]["user_id"]
}
