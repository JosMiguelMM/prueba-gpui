# Arquitectura de la calculadora

La aplicación usa una arquitectura hexagonal ligera dentro de un solo paquete.
Las dependencias siguen la dirección `interfaz → aplicacion → dominio`.

- **Dominio:** evalúa expresiones aritméticas y devuelve `Result<f64, ErrorCalculo>`.
  No conoce el estado de la sesión ni GPUI.
- **Aplicación:** `SesionCalculadora` conserva la entrada, el resultado y el error.
  Ofrece `insertar`, `calcular`, `limpiar` y `texto_pantalla`; traduce los símbolos
  visuales antes de invocar el dominio. Sus campos son privados.
- **Interfaz:** la vista posee una sesión, dirige los eventos a sus métodos y
  notifica a GPUI para actualizar la pantalla. Los componentes manejan el estilo
  y el escalado; el módulo de arranque abre la ventana desde `main`.

El núcleo se expone mediante `lib.rs` para probarlo sin inicializar una ventana.
La evaluación es síncrona y se conservan las reglas de entrada y recuperación de
errores. Porcentaje y raíz cuadrada siguen pendientes, como antes del cambio.

Los puertos de entrada son los métodos públicos de la sesión. Actualmente no hay
servicios externos que requieran puertos de salida. Si se incorpora persistencia,
la aplicación podrá definir un trait y un adaptador implementarlo; el arranque
conectará ambos. No se requieren traits para las operaciones matemáticas.

## Validación

Ejecutar `cargo fmt --check`, `cargo test` y `cargo clippy --all-targets -- -D warnings`.
Las pruebas del dominio verifican precedencia, decimales, sintaxis y errores; las
pruebas de aplicación verifican encadenamiento, reinicio y recuperación de errores.
La interfaz conserva la prueba de escalado.
