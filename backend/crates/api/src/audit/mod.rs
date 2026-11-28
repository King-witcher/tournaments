//! Registro de auditoria, a gravação: quem fez o quê na plataforma inteira,
//! numa tabela só (`audit_events`), gravado por quem age na própria transação
//! (`record`, como o `outbox::emit`). Só depende de `shared`, para todo
//! domínio poder gravar, inclusive `auth` (os eventos de conta). O catálogo
//! das ações está em `action` (o mesmo do check da migration), o evento a
//! gravar em `entry` (alvo, escopo, `details`, IP e navegador só nos de conta)
//! e o antes/depois campo a campo em `changes`. Também a retenção de um ano
//! (`sweep_due`, chamada pelo agendador) e, na conta anonimizada, os valores
//! dos eventos de conta dela (`forget_account_values`). `record_if` faz a ida
//! ao banco mesmo sem evento, para o tempo da resposta não dizer nada (a falha
//! ao entrar). As rotas de leitura ficam em
//! `audit_log`, acima de `tenants`. Decisões em `docs/decisions/audit.md`.

mod action;
mod changes;
mod db;
mod entry;

pub use action::Action;
pub use changes::{Changes, LONG_TEXT};
pub use db::{Sweep, forget_account_values, record, record_all, record_if, sweep_due};
pub use entry::{Actor, Entry, Origin, Target, TargetType};
