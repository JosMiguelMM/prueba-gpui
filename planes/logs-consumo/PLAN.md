# Plan para el panel de consumo en terminal

## Resultado esperado

Al ejecutar `cargo run` en Linux, la terminal muestra una sola tabla debajo de los mensajes de arranque de Cargo. Cada muestra actualiza el mismo bloque, con un intervalo predeterminado de un segundo. Así se pueden leer las métricas mientras se usa la calculadora sin que la salida avance continuamente.

```text
┌ Consumo de prueba-gpui · PID 85462 ┐
│ Recurso                     Actual │
│ CPU                          1,0 % │
│ RAM residente             195,9 MB │
│ Pico de RAM               195,9 MB │
│ VRAM · Radeon               4,3 MB │
│ RAM gráfica · Radeon       46,1 MB │
└────────────────────────────────────┘
```

Alinear los valores a la derecha. Usar un color suave para el encabezado, otro para los valores y un tono atenuado para `Midiendo…` o `Sin datos`. Las etiquetas y unidades deben permitir leer el panel en monocromo. Cada fila gráfica identifica su dispositivo y el tipo de memoria. Reservar espacio para los valores gráficos desde el arranque y escoger abreviaturas que permitan mostrar el valor completo en una terminal estrecha. [Convención NO_COLOR](https://no-color.org/)

## Diseño en Rust

El origen de la salida repetida está en `monitorear`, que pasa `desde_app` a `mostrar` como indicador de salida compacta. Esa rama escribe una línea nueva en cada iteración. El panel manual existente borra la pantalla para refrescarla. El cambio sustituye ambos renderizados interactivos por una vista en línea de altura limitada. [Monitor actual](../../src/interfaz/monitor_recursos/mod.rs#L138)

- **Presentación.** Usar `ratatui` con su backend de `crossterm` y `Viewport::Inline`. El viewport ocupa un bloque dentro de la terminal y `Table` organiza las métricas en columnas. Inicializar un único viewport por sesión y dibujar la muestra dentro del mismo bloque. Verificar la versión disponible, su compatibilidad con el Rust del proyecto y las características mínimas del backend antes de actualizar Cargo. [Viewport en línea](https://docs.rs/ratatui/latest/ratatui/enum.Viewport.html#variant.Inline) · [Tabla de Ratatui](https://ratatui.rs/examples/widgets/table/) · [Crossterm](https://docs.rs/crossterm/latest/crossterm/)
- **Arquitectura.** Poner el renderizado y el ciclo de vida del panel en `src/interfaz/monitor_recursos/terminal.rs`. El bucle que ya toma las muestras en `mod.rs` entrega a la vista el PID y las filas de consumo. `linux.rs` conserva la lectura de los contadores. El dominio, la aplicación y la vista GPUI quedan fuera de esta integración. [Lecturas de Linux](../../src/interfaz/monitor_recursos/linux.rs)
- **Ciclo de vida.** Mantener el monitor como proceso auxiliar para medir el PID de la calculadora. En el modo automático su entrada es una tubería de cierre y su salida va a la terminal. Comprobar con una pseudoterminal que el backend puede inicializar y redimensionar el viewport con esa combinación. Usar la pantalla principal y conservar el modo de entrada habitual de la terminal. Al cerrar, dejar el cursor debajo del panel y restablecer el estilo. [Arranque del monitor](../../src/interfaz/monitor_recursos/mod.rs#L25) · [Terminal de Ratatui](https://docs.rs/ratatui/latest/ratatui/struct.Terminal.html#inline-viewport)
- **Salida sin interfaz interactiva.** Con salida redirigida o `TERM=dumb`, el modo automático omite el panel. El modo manual puede entregar una sola tabla en texto plano mediante `--una-vez`. Con `NO_COLOR`, la tabla interactiva sigue actualizándose en monocromo.

## Pasos de implementación

1. Hacer una comprobación breve del viewport con `stdout` en una pseudoterminal y `stdin` conectado a una tubería. Validar el arranque, el cierre por EOF y el redimensionado. Si el backend necesita una consulta de cursor incompatible con esa combinación, usar los movimientos relativos de Crossterm para actualizar un bloque reservado, sin leer la tubería de cierre desde el renderizador.
2. Extraer la presentación a `terminal.rs` y preparar una tabla de dos columnas. Usar el ancho disponible para acortar etiquetas de dispositivos y dejar suficiente margen para los números. Mantener las filas de GPU visibles durante el arranque y actualizar su contenido cuando lleguen las lecturas.
3. Conectar el panel al arranque en desarrollo y al modo manual `--monitor-recursos`. Retirar la rama que imprime una línea nueva por muestra. Mantener `--una-vez` como salida de texto y el lanzamiento de release con el monitor automático desactivado.
4. Probar el cierre de la ventana, `Ctrl+C` y la terminal redirigida. Mantener visibles los diagnósticos de arranque. Si la inicialización del panel falla, liberar su estado y dejar que la calculadora siga funcionando.

## Criterios de aceptación

| Prueba | Resultado esperado |
| --- | --- |
| `cargo run` durante 30 segundos | Una sola tabla se actualiza in situ. El monitor no añade una línea al historial por muestra. Los mensajes de Cargo anteriores al panel siguen visibles. |
| Inicio de la GPU y uso continuo | Los estados pendientes se sustituyen por valores. Se distinguen RAM del proceso, pico de RAM, VRAM y GTT cuando el controlador reporta cada dato. |
| Cambiar el tamaño de la terminal | Los valores siguen alineados, las etiquetas se acortan cuando hace falta y no aparecen fragmentos de tablas anteriores. |
| Cerrar la ventana o pulsar `Ctrl+C` | La medición se detiene y el prompt queda debajo del último bloque. |
| `NO_COLOR=1 cargo run` | La tabla conserva sus columnas y su actualización en monocromo. |
| `cargo run -- --monitor-recursos --una-vez` | Se imprime una sola tabla. Una redirección a archivo deja texto sin secuencias de control. |
| `cargo run --release` | La calculadora arranca con el monitor automático desactivado. |

Usar el backend de pruebas de Ratatui para verificar el contenido a dos anchos y para comparar muestras sucesivas con los mismos encabezados. Complementar con una prueba de pseudoterminal, porque el búfer de pruebas no reproduce el desplazamiento real ni el comportamiento de la tubería. Ejecutar `cargo fmt --check`, `cargo test` y `cargo check --release`. [Pruebas de terminal con Ratatui](https://ratatui.rs/recipes/testing/)
