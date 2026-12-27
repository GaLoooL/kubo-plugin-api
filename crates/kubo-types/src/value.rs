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

// Conversiones desde los tipos básicos de Rust. Las usa la macro `i18n!` para
// convertir cada Message_Argument (`i18n!("files", count = files.len())`) con
// `Value::from(expr)`, sin que quien escribe el argumento tenga que envolverlo.

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

// `macro_rules!` define una macro: aquí genera una implementación de `From`
// por cada tipo de la lista (`$ty` toma el valor de cada uno). Son enteros
// que caben siempre en un `i64`, así que la conversión no pierde nada.
macro_rules! impl_from_lossless_int {
    ($($ty:ty),*) => {
        $(
            impl From<$ty> for Value {
                fn from(value: $ty) -> Self {
                    Self::Int(i64::from(value))
                }
            }
        )*
    };
}

impl_from_lossless_int!(i8, i16, i32, i64, u8, u16, u32);

// Enteros que pueden no caber en un `i64` (`u64` mayor que `i64::MAX`, o
// `usize` e `isize` en una plataforma de más de 64 bits). Si no caben se
// guardan como texto con sus dígitos: el I18n_Service ya pasa a Fluent como
// texto los enteros mayores que 2^53, así que se muestran igual.
macro_rules! impl_from_wide_int {
    ($($ty:ty),*) => {
        $(
            impl From<$ty> for Value {
                fn from(value: $ty) -> Self {
                    match i64::try_from(value) {
                        Ok(int) => Self::Int(int),
                        Err(_) => Self::String(value.to_string()),
                    }
                }
            }
        )*
    };
}

impl_from_wide_int!(u64, usize, isize);

impl From<f32> for Value {
    fn from(value: f32) -> Self {
        Self::Float(f64::from(value))
    }
}

impl From<f64> for Value {
    fn from(value: f64) -> Self {
        Self::Float(value)
    }
}

impl From<String> for Value {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<&str> for Value {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<&String> for Value {
    fn from(value: &String) -> Self {
        Self::String(value.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_types_convert_into_values() {
        assert_eq!(Value::from(true), Value::Bool(true));
        assert_eq!(Value::from(-3_i8), Value::Int(-3));
        assert_eq!(Value::from(7_u32), Value::Int(7));
        assert_eq!(Value::from(5_usize), Value::Int(5));
        assert_eq!(Value::from(1.5_f32), Value::Float(1.5));
        assert_eq!(Value::from("a"), Value::String("a".to_owned()));
        assert_eq!(Value::from(&"b".to_owned()), Value::String("b".to_owned()));
    }

    #[test]
    fn integers_above_i64_become_text() {
        assert_eq!(Value::from(u64::MAX), Value::String(u64::MAX.to_string()));
        assert_eq!(Value::from(i64::MAX as u64), Value::Int(i64::MAX));
    }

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
