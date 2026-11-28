//! As cópias sendo montadas agora, na instância inteira: duas ao mesmo tempo,
//! e uma por conta. Cada uma segura na memória os dados da conta e uma imagem
//! de até 2 MB, e a API roda com 512 MB: duas por vez cabem com folga, e a
//! terceira recebe 503 em vez de entrar na fila. Uma por conta, para uma
//! conta só não ocupar as duas vagas.

use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
};

/// Cópias simultâneas.
pub const MAX_RUNNING: usize = 2;

/// As contas com cópia em andamento. Clonar é barato; os clones dividem as
/// vagas.
#[derive(Clone, Default, Debug)]
pub struct Running(Arc<Mutex<HashSet<i64>>>);

/// Por que não há vaga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Busy {
    /// [`MAX_RUNNING`] cópias já estão sendo montadas.
    Site,
    /// A conta já tem uma cópia em andamento.
    Account,
}

/// Uma vaga ocupada; largada, fica livre.
#[derive(Debug)]
pub struct Slot {
    running: Running,
    user: i64,
}

impl Running {
    /// Ocupa uma vaga para a conta `user` até o [`Slot`] ser largado.
    pub fn start(&self, user: i64) -> Result<Slot, Busy> {
        let mut users = self.0.lock().expect("trava das cópias");
        if users.contains(&user) {
            return Err(Busy::Account);
        }
        if users.len() >= MAX_RUNNING {
            return Err(Busy::Site);
        }
        users.insert(user);
        Ok(Slot {
            running: self.clone(),
            user,
        })
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        // Mesmo com a trava envenenada (um pânico com ela na mão), a vaga
        // volta: uma vaga presa recusaria toda cópia até o próximo deploy.
        let mut users = match self.running.0.lock() {
            Ok(users) => users,
            Err(poisoned) => poisoned.into_inner(),
        };
        users.remove(&self.user);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_third_waits_for_one_to_end() {
        let running = Running::default();
        let first = running.start(1).unwrap();
        let _second = running.clone().start(2).unwrap();
        assert_eq!(running.start(3).unwrap_err(), Busy::Site);
        drop(first);
        assert!(running.start(3).is_ok());
    }

    #[test]
    fn one_at_a_time_per_account() {
        let running = Running::default();
        let first = running.start(1).unwrap();
        assert_eq!(running.start(1).unwrap_err(), Busy::Account);
        drop(first);
        let _again = running.start(1).unwrap();
        // A conta que já tem uma sabe disso mesmo com o site cheio.
        let _other = running.start(2).unwrap();
        assert_eq!(running.start(1).unwrap_err(), Busy::Account);
    }
}
