//! O superadmin que personifica a conta do pedido: o `auth` o põe em volta do
//! pedido inteiro (`as_impersonator`, no middleware da personificação) e
//! `record` o grava em `impersonator_id` de todo evento de pessoa, sem nenhum
//! domínio precisar saber da personificação. Vale só na tarefa do pedido: o
//! que ele dispara em outra tarefa não grava com ele.

use std::future::Future;

tokio::task_local! {
    static IMPERSONATOR: i64;
}

/// Roda `work` com `impersonator` como quem personifica a conta.
pub async fn as_impersonator<F: Future>(impersonator: i64, work: F) -> F::Output {
    IMPERSONATOR.scope(impersonator, work).await
}

/// Quem personifica a conta do pedido, se alguém personifica.
pub(super) fn current() -> Option<i64> {
    IMPERSONATOR.try_with(|id| *id).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_inside_the_scope() {
        assert_eq!(current(), None);
        assert_eq!(as_impersonator(7, async { current() }).await, Some(7));
        assert_eq!(current(), None);
    }
}
