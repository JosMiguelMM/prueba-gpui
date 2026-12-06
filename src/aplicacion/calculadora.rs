//! Estado y acciones de una sesión de calculadora.

use crate::dominio::{error::ErrorCalculo, operaciones::aritmeticas::evaluar};

/// Sesión de cálculo con entrada, resultado y errores recuperables.
#[derive(Default)]
pub struct SesionCalculadora {
    /// Expresión que el usuario está construyendo o que acaba de evaluar.
    entrada: String,
    /// Indica que la entrada contiene el resultado de un cálculo.
    muestra_resultado: bool,
    /// Mensaje de error más reciente, recuperable mediante una nueva entrada.
    error: Option<String>,
}

impl SesionCalculadora {
    /// Devuelve el texto que debe aparecer en la pantalla.
    pub fn texto_pantalla(&self) -> &str {
        self.error.as_deref().unwrap_or_else(|| {
            if self.entrada.is_empty() {
                "0"
            } else {
                &self.entrada
            }
        })
    }

    /// Indica si la pantalla muestra un mensaje de error recuperable.
    pub fn hay_error(&self) -> bool {
        self.error.is_some()
    }

    /// Incorpora un dígito, operador o paréntesis a la expresión actual.
    ///
    /// Después de un resultado, un operador binario, `√` o `%` continúa desde
    /// ese valor. Un porcentaje al inicio se aplica al cero de la pantalla.
    /// La sintaxis se valida al calcular.
    pub fn insertar(&mut self, token: &str) {
        let habia_resultado = std::mem::take(&mut self.muestra_resultado);
        if self.error.take().is_some()
            || (habia_resultado && !matches!(token, "+" | "−" | "×" | "÷" | "√" | "%"))
        {
            self.entrada.clear();
        }
        if self.entrada.is_empty() && token == "%" {
            self.entrada.push('0');
        }
        if habia_resultado && token == "√" && self.entrada.starts_with('-') {
            // El signo del resultado forma parte del índice.
            self.entrada.insert(0, '(');
            self.entrada.push(')');
        }
        self.entrada.push_str(token);
    }

    /// Evalúa la expresión actual y guarda el resultado o un mensaje recuperable.
    ///
    /// Traduce los operadores visuales a la sintaxis del dominio. Una entrada
    /// vacía o inválida muestra un error que se elimina al insertar o limpiar.
    pub fn calcular(&mut self) {
        if self.hay_error() {
            return;
        }

        let resultado = self.evaluar_entrada();
        self.registrar_calculo(resultado);
    }

    /// Traduce los operadores visuales y evalúa la entrada con el dominio.
    fn evaluar_entrada(&self) -> Result<f64, ErrorCalculo> {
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

        evaluar(&expresion)
    }

    /// Deja el resultado disponible para encadenar y muestra errores recuperables.
    fn registrar_calculo(&mut self, resultado: Result<f64, ErrorCalculo>) {
        self.muestra_resultado = resultado.is_ok();
        match resultado {
            Ok(valor) => {
                self.entrada = valor.to_string();
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    /// Restablece la pantalla y elimina errores y resultados previos.
    pub fn limpiar(&mut self) {
        self.entrada.clear();
        self.muestra_resultado = false;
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

    /// Construye una raíz cúbica con los tokens del teclado y encadena su resultado.
    #[test]
    fn encadena_raiz_cubica_y_operador() {
        let mut sesion = SesionCalculadora::default();
        for token in ["3", "√", "2", "7"] {
            sesion.insertar(token);
        }
        assert_eq!(sesion.texto_pantalla(), "3√27");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "3");

        sesion.insertar("×");
        sesion.insertar("2");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "6");
    }

    /// Permite usar un resultado visible como índice de una raíz.
    #[test]
    fn permite_usar_resultado_como_indice() {
        let mut sesion = SesionCalculadora::default();
        sesion.insertar("2+1");
        sesion.calcular();
        sesion.insertar("√");
        sesion.insertar("−27");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "-3");

        sesion.insertar("√");
        sesion.insertar("8");
        sesion.calcular();
        assert_eq!(
            sesion.texto_pantalla(),
            "El índice de la raíz debe ser un entero positivo"
        );
    }

    /// Muestra un error recuperable al evaluar una raíz cuadrada de un negativo.
    #[test]
    fn recupera_la_sesion_tras_errores_de_raiz() {
        let mut sesion = SesionCalculadora::default();
        sesion.insertar("√");
        sesion.insertar("−9");
        sesion.calcular();
        assert!(sesion.hay_error());

        sesion.insertar("7");
        assert_eq!(sesion.texto_pantalla(), "7");
        sesion.limpiar();
        sesion.insertar("√");
        sesion.insertar("9");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "3");
    }

    /// El porcentaje parte de cero o continúa desde el resultado visible.
    #[test]
    fn inserta_porcentaje_sobre_cero_o_resultado() {
        let mut sesion = SesionCalculadora::default();
        sesion.insertar("%");
        assert_eq!(sesion.texto_pantalla(), "0%");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "0");

        sesion.insertar("20+30");
        sesion.calcular();
        sesion.insertar("%");
        assert_eq!(sesion.texto_pantalla(), "50%");
        sesion.calcular();
        assert_eq!(sesion.texto_pantalla(), "0.5");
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
