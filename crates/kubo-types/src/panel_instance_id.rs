//! Identificador de una instancia de Panel ([`PanelInstanceId`]).
//!
//! Es un UUID. En la aplicación se genera al azar (versión 4); el
//! Headless_Harness usa una secuencia (`from_u128(1)`, `from_u128(2)`, …) para
//! que las pruebas sean deterministas. El crate `uuid` queda oculto detrás de
//! esta API para poder cambiarlo sin tocar a quien use el tipo.

use std::fmt;
use std::str::FromStr;

use uuid::Uuid;

/// Identificador único y estable de una instancia de Panel dentro del Dock_Layout.
///
/// Es `Copy` porque solo ocupa 16 bytes: se puede pasar por valor sin `clone()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PanelInstanceId(Uuid);

impl PanelInstanceId {
    /// Crea un identificador nuevo al azar (UUID versión 4).
    pub fn new_random() -> Self {
        Self(Uuid::new_v4())
    }

    /// Crea un identificador a partir de sus 128 bits.
    ///
    /// Sirve para generadores deterministas en pruebas; no comprueba que el
    /// valor sea un UUID versión 4.
    pub fn from_u128(value: u128) -> Self {
        Self(Uuid::from_u128(value))
    }

    /// Devuelve los 128 bits del identificador.
    pub fn as_u128(self) -> u128 {
        self.0.as_u128()
    }
}

/// Escribe el UUID en minúsculas con guiones, por ejemplo
/// `67e55044-10b1-426f-9247-bb680e5fe0c8`. Es la forma que viaja por el WIT.
impl fmt::Display for PanelInstanceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.hyphenated())
    }
}

impl FromStr for PanelInstanceId {
    type Err = PanelInstanceIdError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match Uuid::try_parse(text) {
            Ok(uuid) => Ok(Self(uuid)),
            Err(_) => Err(PanelInstanceIdError),
        }
    }
}

/// El texto no es un UUID válido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelInstanceIdError;

impl fmt::Display for PanelInstanceIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "panel instance id must be a UUID")
    }
}

impl std::error::Error for PanelInstanceIdError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_form_round_trips() {
        let id = PanelInstanceId::new_random();
        let parsed: PanelInstanceId = id.to_string().parse().unwrap();
        assert_eq!(parsed, id);
    }

    #[test]
    fn random_ids_are_version_4() {
        let id = PanelInstanceId::new_random();
        assert_eq!(id.0.get_version_num(), 4);
    }
}
