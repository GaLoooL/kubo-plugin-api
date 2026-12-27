//! Dato estructurado ([`Value`]) que se intercambia en Commands, Services y
//! eventos entre el núcleo y los plugins (R29.1).
//!
//! La codificación en bytes (Value_Codec) y las conversiones con serde se
//! añaden en la tarea 6.1; aquí solo está el tipo y su igualdad.

use std::collections::BTreeMap;

/// Valor estructurado: nulo, booleano, entero, flotante, texto, bytes, lista o
/// mapa.
///
/// El mapa es un `BTreeMap` (ordenado por clave) para que no haya claves
/// repetidas y para que su recorrido siga siempre el mismo orden.
#[derive(Debug, Clone)]
pub enum Value {
    /// Ausencia de valor.
    Null,
    /// Booleano.
    Bool(bool),
    /// Entero de 64 bits con signo.
    Int(i64),
    /// Flotante de 64 bits.
    Float(f64),
    /// Texto UTF-8.
    String(String),
    /// Secuencia de bytes.
    Bytes(Vec<u8>),
    /// Lista de valores.
    List(Vec<Value>),
    /// Mapa de claves de texto a valores.
    Map(BTreeMap<String, Value>),
}

/// Igualdad que compara los flotantes por su patrón de bits (R29.3).
///
/// Con `==` normal, `NaN != NaN` y `0.0 == -0.0`. Aquí dos flotantes son
/// iguales solo si tienen exactamente los mismos bits, así que un Value que
/// cruza la frontera y vuelve es igual al original aunque contenga un NaN.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Null, Self::Null) => true,
            (Self::Bool(a), Self::Bool(b)) => a == b,
            (Self::Int(a), Self::Int(b)) => a == b,
            (Self::Float(a), Self::Float(b)) => a.to_bits() == b.to_bits(),
            (Self::String(a), Self::String(b)) => a == b,
            (Self::Bytes(a), Self::Bytes(b)) => a == b,
            // Las listas y los mapas comparan sus elementos con esta misma
            // función, así que la regla de los flotantes se aplica en todo el árbol.
            (Self::List(a), Self::List(b)) => a == b,
            (Self::Map(a), Self::Map(b)) => a == b,
            _ => false,
        }
    }
}

// Como la igualdad por bits es reflexiva (todo valor es igual a sí mismo,
// incluso NaN), `Value` puede implementar `Eq`.
impl Eq for Value {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floats_compare_by_bits() {
        assert_eq!(Value::Float(f64::NAN), Value::Float(f64::NAN));
        assert_ne!(Value::Float(0.0), Value::Float(-0.0));
        assert_eq!(
            Value::List(vec![Value::Float(f64::NAN)]),
            Value::List(vec![Value::Float(f64::NAN)])
        );
    }

    #[test]
    fn different_variants_are_not_equal() {
        assert_ne!(Value::Int(1), Value::Float(1.0));
        assert_ne!(Value::Null, Value::Bool(false));
    }
}
