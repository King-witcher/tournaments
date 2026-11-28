//! Registro de auditoria, um arquivo por frente: a base (as três leituras,
//! quem vê o quê, filtros, cursor, retenção, anonimizar), a conta, a
//! comunidade e o torneio (o que cada ação grava) e o rastro que sobrevive à
//! exclusão de conta (`trace`). As regras do banco ficam em `schema::audit` e
//! `schema::trace`.

mod account;
mod base;
mod tenant;
mod tournament;
mod trace;

use serde_json::Value;
use sqlx::PgPool;

/// Os códigos das ações de uma página, na ordem.
pub fn actions(page: &Value) -> Vec<&str> {
    page["items"]
        .as_array()
        .unwrap_or_else(|| panic!("não é página: {page}"))
        .iter()
        .map(|item| item["action"].as_str().unwrap())
        .collect()
}

/// Os eventos gravados, na ordem: `(action, details, changes)`.
pub async fn recorded(db: &PgPool) -> Vec<(String, Value, Value)> {
    sqlx::query_as("select action, details, changes from audit_events order by id")
        .fetch_all(db)
        .await
        .unwrap()
}

/// Esvazia o registro: os testes da base partem do que só eles gravam, sem o
/// que o preparo (criar a comunidade, entrar) já registrou.
pub async fn clear(db: &PgPool) {
    sqlx::query("delete from audit_events")
        .execute(db)
        .await
        .unwrap();
}
