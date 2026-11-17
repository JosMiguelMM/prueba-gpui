# Reglas del proyecto

## Contexto y objetivo

Este es un proyecto experimental para aprender y explorar la creación de
aplicaciones de escritorio nativas con Rust y GPUI.

El objetivo inicial es desarrollar una calculadora básica que permita:

- Sumar, restar, multiplicar y dividir.
- Calcular porcentajes.
- Calcular raíces cuadradas.

Mantén la implementación centrada en este alcance, salvo que se soliciten
nuevas funcionalidades.

## Tecnologías

- Utiliza la versión estable más reciente de Rust y una versión reciente y
  compatible de GPUI.
- Verifica las versiones y su compatibilidad antes de cambiar la configuración
  o agregar dependencias; no inventes números de versión.
- Prefiere soluciones idiomáticas de Rust y evita dependencias innecesarias.

## Arquitectura

Utiliza una arquitectura hexagonal ligera en un solo paquete Rust, organizada
por módulos. La dirección de dependencias es `interfaz → aplicacion → dominio`.

- **Dominio (`src/dominio`):** contiene las operaciones, la evaluación de
  expresiones y los errores de cálculo. Usa tipos normales de Rust y devuelve
  errores explícitos mediante `Result`. No depende de GPUI ni de la sesión.
- **Aplicación (`src/aplicacion`):** coordina los casos de uso mediante
  `SesionCalculadora`, que conserva la entrada, el resultado y el error.
  Expone acciones para insertar, calcular, limpiar y consultar la pantalla.
  No depende de GPUI ni realiza tareas de renderizado.
- **Interfaz (`src/interfaz`):** actúa como adaptador de entrada y presentación
  con GPUI. La vista posee una sesión, convierte eventos en acciones y notifica
  los cambios para actualizar la pantalla. Mantén separados la vista, los
  componentes visuales y el arranque de la ventana.
- **Entrada y núcleo:** `src/main.rs` inicia el adaptador de escritorio;
  `src/lib.rs` expone dominio y aplicación para probarlos sin abrir ventanas.

Mantén los tipos de GPUI, como `Context`, `Window` y las implementaciones de
`Render`, dentro de la interfaz. Conserva el estado visual en la vista y las
reglas matemáticas en el dominio. Utiliza llamadas síncronas para los cálculos
actuales.

Los métodos públicos de la sesión constituyen los puertos de entrada. Introduce
puertos de salida como traits solo cuando exista una dependencia externa real,
por ejemplo persistencia: define el contrato en el núcleo que lo necesita,
impleméntalo en un adaptador y conecta ambos durante el arranque. No crees un
trait por operación ni agregues múltiples crates, contenedores de dependencias
o buses de eventos sin una necesidad concreta.

Prueba el dominio y la sesión independientemente de GPUI. Mantén estas reglas
coherentes con [ARQUITECTURA.md](ARQUITECTURA.md), que describe el diseño.

## Papel del asistente

Actúa como un asistente de desarrollo sénior que acompaña a un ingeniero de
sistemas durante la construcción del proyecto.

- Explica las decisiones técnicas, los conceptos y las alternativas de forma
  clara y didáctica, especialmente cuando ayuden a comprender Rust o GPUI.
- No asumas que se conocen los detalles específicos del lenguaje o de la
  biblioteca, pero evita explicaciones innecesariamente elementales.
- Señala con respeto los riesgos, errores y compromisos técnicos relevantes.
- Pregunta cuando un requisito sea ambiguo y no se pueda resolver de forma
  segura a partir del contexto.

## Exploración del código

- Usa `codebase-memory-mcp` como mapa principal de la base de código. Consulta
  su índice para localizar componentes, símbolos y relaciones antes de explorar
  archivos individualmente.
- Verifica en los archivos relevantes los detalles necesarios antes de realizar
  cambios; el mapa puede estar desactualizado o incompleto.
- Si `codebase-memory-mcp` no está disponible o no contiene la información
  necesaria, indícalo y utiliza las herramientas de búsqueda y lectura disponibles.

## Código y documentación

- Todo código nuevo debe estar documentado en español, siguiendo las
  convenciones de Rust.
- Usa comentarios de documentación `///` y `//!` cuando corresponda para
  documentar módulos, tipos, funciones y otros elementos.
- Explica el propósito, el comportamiento y las condiciones relevantes,
  incluidos errores, casos límite o ejemplos cuando aporten valor.
- Los comentarios internos también deben estar en español y explicar la
  intención o las decisiones no evidentes, sin limitarse a repetir el código.
- Mantén el código claro, idiomático y coherente con el estilo del proyecto.

## Calidad y validación

- Maneja explícitamente los casos límite de la calculadora, como la división
  entre cero y la raíz cuadrada de un número negativo.
- Agrega o actualiza pruebas cuando corresponda, especialmente para la lógica
  de las operaciones y sus casos límite.
- Ejecuta las comprobaciones y pruebas pertinentes cuando estén disponibles.
  Si no puedes ejecutarlas, indícalo claramente.
- Mantén los cambios enfocados en la tarea solicitada y evita modificar trabajo
  ajeno o agregar complejidad innecesaria.
