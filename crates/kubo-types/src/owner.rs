//! Propietario de un recurso ([`Owner`]): el núcleo o un Plugin concreto.
//!
//! Los textos traducibles, las traducciones y otras contribuciones se agrupan
//! por propietario, para que cada uno use solo sus propios recursos y para
//! poder retirar todo lo de un plugin cuando se deshabilita.

use crate::PluginId;

/// Quién es dueño de un recurso: Kubo_Core o un Plugin.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Owner {
    /// El propio núcleo (Kubo_Core).
    Kubo,
    /// El Plugin con este identificador.
    Plugin(PluginId),
}
