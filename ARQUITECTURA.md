# Arquitectura de la calculadora

La aplicación usa una arquitectura hexagonal ligera dentro de un solo paquete.
Las dependencias siguen la dirección `interfaz → aplicacion → dominio`.

- **Dominio:** evalúa expresiones aritméticas y devuelve `Result<f64, ErrorCalculo>`.
  No conoce el estado de la sesión ni GPUI.
- **Aplicación:** `SesionCalculadora` conserva la entrada, el resultado y el error.
  Ofrece `insertar`, `calcular`, `limpiar`, `texto_pantalla` y `hay_error`.
  Traduce los símbolos visuales antes de invocar el dominio. Sus campos son privados.
- **Interfaz:** la vista posee una sesión, dirige los eventos a sus métodos y
  notifica a GPUI para actualizar la pantalla. Los componentes manejan el estilo
  y el escalado; el módulo de arranque abre la ventana desde `main`.

El núcleo se expone mediante `lib.rs` para probarlo sin inicializar una ventana.
La evaluación es síncrona. El porcentaje posfijo divide entre cien el número o
grupo anterior cuando se evalúa la expresión. La raíz usa el entero positivo
escrito antes de `√` como índice, con índice dos si se omite. Las raíces de
índice par de números negativos producen un error recuperable al limpiar o
ingresar una nueva expresión.

Los puertos de entrada son los métodos públicos de la sesión. Actualmente no hay
servicios externos que requieran puertos de salida. Si se incorpora persistencia,
la aplicación podrá definir un trait y un adaptador implementarlo; el arranque
conectará ambos. No se requieren traits para las operaciones matemáticas.

## Validación

Ejecutar `cargo fmt --check`, `cargo test` y `cargo clippy --all-targets -- -D warnings`.
Las pruebas del dominio verifican precedencia, decimales, sintaxis y errores; las
pruebas de aplicación verifican encadenamiento, reinicio y recuperación de errores.
La interfaz conserva la prueba de escalado.
