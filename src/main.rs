//! Punto de entrada del adaptador de escritorio de la calculadora.

mod interfaz;

/// Inicia la interfaz GPUI, propietaria de la sesión de cálculo.
fn main() {
    interfaz::iniciar();
}
