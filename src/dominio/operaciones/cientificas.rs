//! Operaciones unarias de raíz cuadrada y porcentaje.

use crate::dominio::error::ErrorCalculo;

/// Calcula la raíz cuadrada real de un valor.
///
/// # Errores
///
/// Devuelve `RaizDeNegativo` para valores negativos finitos y
/// `ResultadoNoFinito` para infinito o NaN.
pub fn raiz_cuadrada(valor: f64) -> Result<f64, ErrorCalculo> {
    let valor = validar_finito(valor)?;
    if valor < 0.0 {
        return Err(ErrorCalculo::RaizDeNegativo);
    }
    Ok(valor.sqrt())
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
