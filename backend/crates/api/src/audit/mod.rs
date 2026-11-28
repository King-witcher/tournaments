//! Registro de auditoria, a gravação: quem fez o quê na plataforma inteira,
//! numa tabela só (`audit_events`), gravado por quem age na própria transação
//! (`record`, como o `outbox::emit`). Só depende de `shared`, para todo
//! domínio poder gravar, inclusive `auth` (os eventos de conta). O catálogo
//! das ações está em `action` (o mesmo do check da migration), o evento a
//! gravar em `entry` (alvo, escopo, `details`, IP e navegador só nos de conta)
//! e o antes/depois campo a campo em `changes`. Também a retenção de um ano
//! (`sweep_due`, chamada pelo agendador) e, na conta anonimizada, os valores
//! dos eventos de conta dela (`forget_account_values`; o IP e o navegador
//! ficam). `record_if` faz a ida ao banco mesmo sem evento, para o tempo da
//! resposta não dizer nada (a falha ao entrar). Em `trace`, o rastro que
//! sobrevive à exclusão de conta, só para a administração do site: o registro
//! selado da conta (`seal_account`) e quem enviou cada upload registrado, de
//! onde (`record_uploads`, chamado por `images`, `screenshots`, `tickets` e
//! `feedback`); a mesma passada diária os apaga, respeitando a retenção legal.
//! Em `impersonation`, o superadmin que personifica a conta do pedido (posto
//! pelo `auth` em volta dele), que todo evento de pessoa grava junto.
//! As rotas de leitura ficam em `audit_log`, acima de `tenants`. Decisões em
//! `docs/decisions/audit.md` e `docs/decisions/deletion.md`.

mod action;
mod changes;
mod db;
mod entry;
mod impersonation;
mod trace;

pub use action::Action;
pub use changes::{Changes, LONG_TEXT};
pub use db::{Sweep, forget_account_values, record, record_all, record_if, sweep_due};
pub use entry::{Actor, Entry, Origin, Target, TargetType};
pub use impersonation::as_impersonator;
pub use trace::{Client, Upload, UploadKind, record_uploads, seal_account};
