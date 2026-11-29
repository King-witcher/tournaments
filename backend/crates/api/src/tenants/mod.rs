//! Tenants ("comunidades"): criar, listar os meus, ver um, editar nome,
//! descrição e endereço (o owner; o antigo fica livre na hora, e o banco
//! reescreve o caminho nos avisos guardados), transferir a posse (o owner rebaixa
//! a si mesmo a organizer e promove outro membro, numa transação, dentro do
//! limite de tenants por owner) e excluir (`deletion`:
//! sem torneio iniciado ou encerrado, na hora; com histórico, o owner agenda
//! para 7 dias, a comunidade fica só leitura até lá, o agendador avisa o
//! owner na véspera e apaga na data). Também é a base de
//! todo dado de tenant:
//! `TenantId`, `Role`, o extractor `TenantMember` (que recusa escrita na
//! comunidade com a exclusão agendada; `DuringDeletion` passa; `Memberships`
//! traz todas as participações de quem vê) e as regras de
//! apelido, que os outros domínios usam nas rotas `/tenants/{slug}/...`, e o
//! que a comunidade emite no outbox (`changed`, `access_lost`,
//! `organizing_changed`; `staff` são os destinatários dos avisos da
//! organização). `TenantMember::audit` começa o evento do registro de
//! auditoria de quem pede, no escopo da comunidade.

mod access;
mod changes;
mod db;
mod deletion;
mod handlers;
mod nickname;
mod slug;
mod types;

use utoipa_axum::{router::OpenApiRouter, routes};

use crate::AppState;

pub use access::{DuringDeletion, Memberships, Organizer, Owner, Role, TenantId, TenantMember};
pub use changes::{access_lost, changed, organizing_changed};
pub use db::{free_invite_code, my_tenant, people, staff, standing};
pub use deletion::{delete_due, remind_due as remind_due_deletions};
pub use nickname::{default_nickname, validate_nickname};
pub use types::{MyTenant, PersonLabel};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(handlers::create_tenant, handlers::list_my_tenants))
        .routes(routes!(handlers::get_tenant, handlers::update_tenant))
        .routes(routes!(handlers::transfer_ownership))
        .routes(routes!(
            deletion::preview_tenant_deletion,
            deletion::request_tenant_deletion,
            deletion::cancel_tenant_deletion
        ))
}
