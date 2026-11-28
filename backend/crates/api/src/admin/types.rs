use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::shared::Locale;

/// Busca e página das listas da administração.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct AdminQuery {
    /// Parte do nome ou do endereço (comunidades), do nome ou do email
    /// (contas), sem diferença de maiúsculas; o id inteiro também acha a
    /// conta.
    pub q: Option<String>,
    /// Página, de 1 em diante. Sem ela, 1.
    #[param(minimum = 1)]
    pub page: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct AdminPerson {
    pub user_id: i64,
    /// Vazio: o marcador de conta excluída.
    pub display_name: String,
}

#[derive(Serialize, ToSchema)]
pub struct AdminTenant {
    pub slug: String,
    pub name: String,
    /// `null` só no meio de uma troca de posse.
    pub owner: Option<AdminPerson>,
    /// Membros ativos.
    pub members: i64,
    pub tournaments: i64,
    pub created_at: DateTime<Utc>,
    /// A exclusão agendada.
    pub deletion_due_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, ToSchema)]
pub struct AdminTenantPage {
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Da mais nova à mais antiga.
    pub items: Vec<AdminTenant>,
}

/// Uma comunidade de uma conta.
#[derive(Serialize, Deserialize, ToSchema, Debug)]
pub struct AdminTenantRef {
    pub slug: String,
    pub name: String,
}

#[derive(Serialize, ToSchema)]
pub struct AdminAccount {
    pub user_id: i64,
    /// Vazio: o marcador de conta excluída.
    pub display_name: String,
    pub deleted: bool,
    pub discord: bool,
    pub google: bool,
    pub password: bool,
    pub email: Option<String>,
    /// As comunidades em que é membro ativo, na ordem em que entrou.
    pub tenants: Vec<AdminTenantRef>,
    pub is_superadmin: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct AdminAccountPage {
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Da mais nova à mais antiga.
    pub items: Vec<AdminAccount>,
}

#[derive(Deserialize)]
pub struct AccountPath {
    pub user_id: i64,
}

/// O email que a administração põe numa conta.
#[derive(Deserialize, ToSchema)]
pub struct AccountEmailBody {
    #[schema(example = "rapha@gmail.com")]
    pub email: String,
}

#[derive(Serialize, ToSchema)]
pub struct AccountEmailSent {
    /// O endereço na forma canônica, para onde o link foi.
    pub email: String,
}

/// Como ver o site como a conta.
#[derive(Deserialize, ToSchema)]
pub struct ImpersonationBody {
    /// `false`: só ver ("Ver como"); `true`: agir como ela ("Entrar como").
    pub write: bool,
}

/// A conta que a administração cria.
#[derive(Deserialize, ToSchema)]
pub struct NewAccountBody {
    pub display_name: String,
    /// Não precisa existir: nada é mandado a ele.
    #[schema(example = "rapha@telefrag.invalid")]
    pub email: String,
    pub password: String,
    /// O idioma da conta. Sem ele, `pt`.
    pub locale: Option<Locale>,
}

#[derive(Serialize, ToSchema)]
pub struct NewAccount {
    pub user_id: i64,
    /// O endereço na forma canônica, o login da conta.
    pub email: String,
}

#[derive(Serialize, ToSchema)]
pub struct ScannerBan {
    /// O IP, ou o bloco /64 do IPv6 (`2001:db8:0:1::/64`).
    pub ip: String,
    pub until: DateTime<Utc>,
}

#[derive(Deserialize, ToSchema)]
pub struct UnbanBody {
    /// Como a lista mostra.
    pub ip: String,
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ScannerQuery {
    /// Página, de 1 em diante. Sem ela, 1.
    #[param(minimum = 1)]
    pub page: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct ScannerBanPage {
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    /// Do ban mais recente ao mais antigo (todo ban dura o mesmo).
    pub items: Vec<ScannerBan>,
}
