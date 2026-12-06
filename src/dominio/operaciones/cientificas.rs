//! Operaciones de raíz real y porcentaje.

use crate::dominio::error::ErrorCalculo;

/// Calcula la raíz cuadrada real de un valor.
///
/// # Errores
///
/// Devuelve `RaizDeNegativo` para valores negativos finitos y
/// `ResultadoNoFinito` para infinito o NaN.
pub fn raiz_cuadrada(valor: f64) -> Result<f64, ErrorCalculo> {
    raiz(2.0, valor)
}

/// Calcula la raíz real de un valor con un índice entero positivo.
///
/// Los números negativos admiten raíces de índice impar.
///
/// # Errores
///
/// Devuelve `IndiceRaizInvalido` para índices menores que uno o fraccionarios,
/// `RaizDeNegativo` para raíces pares de números negativos y
/// `ResultadoNoFinito` para infinito o NaN.
pub fn raiz(indice: f64, valor: f64) -> Result<f64, ErrorCalculo> {
    let indice = validar_finito(indice)?;
    let valor = validar_finito(valor)?;
    if indice < 1.0 || indice.fract() != 0.0 {
        return Err(ErrorCalculo::IndiceRaizInvalido);
    }
    if valor < 0.0 && indice % 2.0 == 0.0 {
        return Err(ErrorCalculo::RaizDeNegativo);
    }

    Ok(match indice {
        1.0 => valor,
        2.0 => valor.sqrt(),
        3.0 => valor.cbrt(),
        _ => valor.abs().powf(1.0 / indice).copysign(valor),
    })
}

/// Convierte un porcentaje a su proporción dividiéndolo entre cien.
///
/// # Errores
///
/// Devuelve `ResultadoNoFinito` para infinito o NaN.
pub fn porcentaje(valor: f64) -> Result<f64, ErrorCalculo> {
    Ok(validar_finito(valor)? / 100.0)
}

/// Impide aplicar una operación a un valor que no sea finito.
fn validar_finito(valor: f64) -> Result<f64, ErrorCalculo> {
    if valor.is_finite() {
        Ok(valor)
    } else {
        Err(ErrorCalculo::ResultadoNoFinito)
    }
}

#[cfg(test)]
mod pruebas {
    use super::{porcentaje, raiz_cuadrada};
    use crate::dominio::error::ErrorCalculo;

    /// La raíz admite cero y decimales, y rechaza los valores negativos.
    #[test]
    fn calcula_raices_reales() {
        assert_eq!(raiz_cuadrada(0.0), Ok(0.0));
        assert_eq!(raiz_cuadrada(2.25), Ok(1.5));
        assert_eq!(raiz_cuadrada(-9.0), Err(ErrorCalculo::RaizDeNegativo));
    }

    /// Ambas operaciones rechazan valores que no representan un número finito.
    #[test]
    fn rechaza_valores_no_finitos() {
        for valor in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert_eq!(raiz_cuadrada(valor), Err(ErrorCalculo::ResultadoNoFinito));
            assert_eq!(porcentaje(valor), Err(ErrorCalculo::ResultadoNoFinito));
        }
    }
}
