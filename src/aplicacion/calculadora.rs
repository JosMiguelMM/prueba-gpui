//! Estado y acciones de una sesión de calculadora.

use crate::dominio::operaciones::aritmeticas::evaluar;

/// Sesión de cálculo con entrada, resultado y errores recuperables.
#[derive(Default)]
pub struct SesionCalculadora {
    /// Expresión que el usuario está construyendo o que acaba de evaluar.
    entrada: String,
    /// Resultado más reciente, mostrado hasta que se introduzca otro valor.
    resultado: Option<String>,
    /// Mensaje de error más reciente, recuperable mediante una nueva entrada.
    error: Option<String>,
}

impl SesionCalculadora {
    /// Devuelve el texto que debe aparecer en la pantalla.
    pub fn texto_pantalla(&self) -> &str {
        self.error
            .as_deref()
            .or(self.resultado.as_deref())
            .unwrap_or_else(|| {
                if self.entrada.is_empty() {
                    "0"
                } else {
                    &self.entrada
                }
            })
    }

    /// Incorpora un dígito, operador o paréntesis a la expresión actual.
    ///
    /// Después de un error inicia una entrada nueva. Después de un resultado,
    /// los operadores visuales `+`, `−`, `×` y `÷` continúan desde ese valor;
    /// cualquier otro token inicia otra expresión. La sintaxis se valida al calcular.
    pub fn insertar(&mut self, token: &str) {
        if self.error.take().is_some() {
            self.entrada.clear();
            self.resultado = None;
        }
        if let Some(resultado) = self.resultado.take() {
            if matches!(token, "+" | "−" | "×" | "÷") {
                self.entrada = resultado;
            } else {
                self.entrada.clear();
            }
        }
        self.entrada.push_str(token);
    }

    /// Evalúa la expresión actual y guarda el resultado o un mensaje recuperable.
    ///
    /// Traduce los operadores visuales a la sintaxis del dominio. Una entrada
    /// vacía o inválida muestra un error que se elimina al insertar o limpiar.
    pub fn calcular(&mut self) {
        let expresion: String = self
            .entrada
            .chars()
            .map(|caracter| match caracter {
                '×' => '*',
                '÷' => '/',
                '−' => '-',
                otro => otro,
            })
            .collect();

        match evaluar(&expresion) {
            Ok(resultado) => {
                self.resultado = Some(resultado.to_string());
                self.error = None;
            }
            Err(error) => {
                self.resultado = None;
                self.error = Some(error.to_string());
            }
        }
    }

    /// Restablece la pantalla y elimina errores y resultados previos.
    pub fn limpiar(&mut self) {
        self.entrada.clear();
        self.resultado = None;
        self.error = None;
    }
}

#[cfg(test)]
mod tests {
    use super::SesionCalculadora;

    /// Comprueba que la entrada visual se traduce y evalúa con la precedencia correcta.
    #[test]
    fn calcula_expresion_ingresada_con_simbolos_visuales() {
        let mut calculadora = SesionCalculadora::default();
        for token in ["2", "+", "3", "×", "4"] {
            calculadora.insertar(token);
        }

        calculadora.calcular();

        assert_eq!(calculadora.texto_pantalla(), "14");
    }

    /// Comprueba que se puede continuar desde un resultado con otro operador.
    #[test]
    fn permite_encadenar_una_operacion_desde_el_resultado() {
        let mut calculadora = SesionCalculadora::default();
        for token in ["2", "+", "3"] {
            calculadora.insertar(token);
        }
        calculadora.calcular();
        calculadora.insertar("×");
        calculadora.insertar("4");
        calculadora.calcular();

        assert_eq!(calculadora.texto_pantalla(), "20");
    }

    /// Comprueba que los errores se muestran y que una nueva entrada los limpia.
    #[test]
    fn muestra_error_y_se_recupera_con_una_nueva_entrada() {
        let mut calculadora = SesionCalculadora::default();
        for token in ["1", "÷", "0"] {
            calculadora.insertar(token);
        }
        calculadora.calcular();
        assert_eq!(
            calculadora.texto_pantalla(),
            "No se puede dividir entre cero"
        );

        calculadora.insertar("7");
        assert_eq!(calculadora.texto_pantalla(), "7");
    }

    /// Comprueba que borrar restablece la entrada y cualquier mensaje anterior.
    #[test]
    fn borrar_restablece_la_calculadora() {
        let mut calculadora = SesionCalculadora::default();
        calculadora.insertar("9");
        calculadora.calcular();
        calculadora.limpiar();

        assert_eq!(calculadora.texto_pantalla(), "0");
    }

    /// Una sesión nueva presenta cero y rechaza una evaluación sin entrada.
    #[test]
    fn entrada_vacia_muestra_error_recuperable() {
        let mut sesion = SesionCalculadora::default();
        assert_eq!(sesion.texto_pantalla(), "0");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "La expresión no es válida");
        sesion.limpiar();
        assert_eq!(sesion.texto_pantalla(), "0");
        sesion.insertar("3");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "3");
    }

    /// Un dígito después de un resultado inicia una expresión nueva.
    #[test]
    fn digito_despues_del_resultado_inicia_otra_expresion() {
        let mut sesion = SesionCalculadora::default();
        sesion.insertar("2+3");
        sesion.calcular();
        sesion.insertar("7");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "7");
    }

    /// Traduce resta y división visuales antes de evaluar el dominio.
    #[test]
    fn traduce_resta_y_division() {
        let mut sesion = SesionCalculadora::default();
        sesion.insertar("(8−2)÷3");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "2");
    }
}
