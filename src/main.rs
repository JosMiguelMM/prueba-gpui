//! Punto de entrada del adaptador de escritorio de la calculadora.

mod interfaz;

use std::process::ExitCode;

/// Despacha el monitor de Linux o abre la calculadora.
fn main() -> ExitCode {
    #[cfg(target_os = "linux")]
    if let Some(salida) = interfaz::monitor_recursos::ejecutar_argumentos() {
        return salida;
    }

    #[cfg(all(target_os = "linux", debug_assertions))]
    let _monitor = interfaz::monitor_recursos::MonitorDesarrollo::iniciar();

    interfaz::iniciar();
    ExitCode::SUCCESS
}
