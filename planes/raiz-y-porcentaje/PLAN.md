# Plan para implementar raíz cuadrada y porcentaje

## Resultado esperado

- La tecla `√` calcula de inmediato la raíz de la expresión completa o del resultado que ya se muestra. Por ejemplo, `9 → √` muestra `3` y `9 + 7 → √` muestra `4`.
- La tecla `%` agrega un operador posfijo al último número o grupo entre paréntesis. Al pulsar `=`, ese valor se divide entre `100`. Así, `50% = 0.5`, `200 × 10% = 20` y `200 + 10% = 200.1`. Para aumentar `200` un `10%`, se puede escribir `200 × (1 + 10%)`.
- Ambas teclas funcionan con el resultado anterior. Desde `6 × 6 → =`, pulsar `√` muestra `6`. Desde `20 + 30 → =`, pulsar `% → =` muestra `0.5`.
- Con la sesión vacía, `√` y `%` parten del `0` que muestra la pantalla. Una expresión incompleta o una raíz de un número negativo muestra un error recuperable con `C` o con una nueva entrada.

## Pasos de implementación

1. **Dominio.** Implementar las operaciones sobre `f64` en [cientificas.rs](../../src/dominio/operaciones/cientificas.rs). Usar `f64::sqrt` para la raíz y añadir en [error.rs](../../src/dominio/error.rs) una variante para raíces de números negativos con el mensaje «No se puede calcular la raíz cuadrada de un número negativo». Devolver `ResultadoNoFinito` para valores no finitos y admitir la raíz de cero. Documentar las funciones y los errores con Rustdoc en español.
2. **Evaluación de porcentajes.** Incorporar en [aritmeticas.rs](../../src/dominio/operaciones/aritmeticas.rs) un nivel posfijo entre el valor primario y los signos unarios. El porcentaje tiene prioridad sobre las cuatro operaciones aritméticas. Por ejemplo, `-25%` equivale a `-(25%)` y `(20 + 30)%` equivale a `0.5`. Admitir un solo `%` por valor primario y devolver `SintaxisInvalida` para entradas como `%2`, `2+%` y `50%%`.
3. **Sesión.** En [calculadora.rs](../../src/aplicacion/calculadora.rs), reutilizar la normalización de símbolos y la gestión de resultado y error. Para la raíz, tomar el resultado vigente o evaluar la entrada y aplicar la operación del dominio. Registrar el valor transformado como base para `=`, otra raíz o un operador binario. Para el porcentaje, permitir que `insertar("%")` continúe desde un resultado y usar `0%` si la sesión empieza vacía. Comprobar que los dígitos pueden iniciar una expresión nueva después de un resultado o de un error.
4. **Interfaz.** En [vista.rs](../../src/interfaz/vista.rs), conectar las teclas existentes con `tecla` y `cx.notify()`, siguiendo el patrón de `=` y los demás operadores. Enviar `√` a la acción de la sesión y `%` a `insertar`. Retirar `tecla_inactiva` de [componentes.rs](../../src/interfaz/componentes.rs) si pierde su último uso.
5. **Documentación.** Al implementar el cambio, actualizar [ARQUITECTURA.md](../../ARQUITECTURA.md) y reflejar los escenarios en la especificación de interfaz de OpenSpec. El [cambio de evaluación aritmética](../../openspec/changes/add-arithmetic-expression-evaluation/specs/calculator-ui/spec.md) todavía describe ambas teclas como inactivas y debe servir de base para el cambio posterior.

## Criterios de aceptación

| Entrada o acción | Resultado esperado |
| --- | --- |
| `0 → √`, `2.25 → √`, `9 + 7 → √` | `0`, `1.5`, `4`, respectivamente |
| `−9 → √`, seguido de `7` | Mensaje de raíz negativa y luego una nueva entrada con `7` |
| `2 + → √` | Mensaje de expresión no válida |
| `81 → √ → = → √ → × 2 → =` | Tras `√ → =`, la pantalla sigue en `9`. El resultado final es `6` |
| `50%`, `−25%`, `(20 + 30)%` | `0.5`, `-0.25`, `0.5` al evaluar |
| `200 × 10%`, `200 + 10%` | `20` y `200.1` al evaluar |
| `1 ÷ 0%`, `50%%` | Error de división entre cero y error de sintaxis, respectivamente |
| `20 + 30 → = → % → =` | `0.5` |
| `√` o `% → =` tras pulsar `C` | `0` |

Agregar pruebas unitarias del dominio y de la sesión que cubran estos flujos, incluida la recuperación con `C` y la validación de valores no finitos. Con la implementación lista, ejecutar `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test`. Abrir la calculadora con `cargo run` para comprobar que ambas teclas responden y que el resultado y los errores son legibles en el tamaño mínimo de ventana.
