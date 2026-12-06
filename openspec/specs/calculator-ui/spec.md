# calculator-ui Specification

## Purpose

Presenta una calculadora básica en una ventana nativa con evaluación de expresiones y errores recuperables.

## Requirements

### Requirement: La interfaz muestra una pantalla y un teclado básico
La interfaz SHALL mostrar una pantalla con el valor inicial `0` y botones visibles para los dígitos del 0 al 9, suma, resta, multiplicación, división, porcentaje, raíz, separador decimal, paréntesis, borrar e igual.

#### Scenario: Se muestra la calculadora al abrir la aplicación
- **WHEN** se inicia la aplicación
- **THEN** la interfaz presenta la pantalla con `0` y todos los botones requeridos

### Requirement: La interfaz permite construir y evaluar expresiones

La interfaz SHALL permitir construir expresiones con dígitos, punto decimal, operaciones básicas y paréntesis. El botón `=` SHALL mostrar el resultado o un error recuperable, y `C` SHALL restablecer la pantalla a `0`.

#### Scenario: Se evalúa una expresión aritmética

- **WHEN** se introduce `2 + 3 × 4` y se pulsa `=`
- **THEN** la pantalla muestra `14`

### Requirement: La tecla de raíz admite un índice opcional

La tecla `√` SHALL insertar el radical en la expresión. Al pulsar `=`, el número o grupo anterior SHALL indicar el índice, que debe ser un entero positivo. Si se omite, el índice SHALL ser dos. Las raíces de índice impar SHALL aceptar radicandos negativos.

#### Scenario: Se calcula una raíz cúbica

- **WHEN** se introduce `3√27` y se pulsa `=`
- **THEN** la pantalla muestra `3`

#### Scenario: Se omite el índice

- **WHEN** se introduce `√(9 + 7)` y se pulsa `=`
- **THEN** la pantalla muestra `4`

#### Scenario: Se intenta calcular una raíz par de un número negativo

- **WHEN** se introduce `√−9` y se pulsa `=`
- **THEN** la pantalla muestra un error y permite recuperarse con `C` o con una nueva entrada

### Requirement: La tecla de porcentaje añade un operador posfijo

La tecla `%` SHALL añadir un operador que divide entre cien el número o grupo anterior al evaluar la expresión. Si se pulsa con un resultado visible, ese resultado SHALL convertirse en el operando. Si la sesión está vacía, el operando SHALL ser cero.

#### Scenario: Se calcula un porcentaje de una cantidad

- **WHEN** se introduce `200 × 10%` y se pulsa `=`
- **THEN** la pantalla muestra `20`

#### Scenario: Se calcula el porcentaje de un resultado

- **WHEN** la pantalla muestra el resultado `50` y se pulsa `%` seguido de `=`
- **THEN** la pantalla muestra `0.5`

### Requirement: La calculadora adapta sus elementos al tamaño de la ventana
La interfaz SHALL abrir en una ventana compacta, permitir redimensionarla y distribuir pantalla, teclado, texto y separaciones según el espacio disponible. SHALL mantener cuatro columnas y el cero de doble ancho, sin recortes, solapamientos ni desplazamiento desde el tamaño mínimo admitido.

#### Scenario: Se amplía o reduce la ventana
- **WHEN** se cambia el tamaño entre el mínimo admitido y una ventana grande
- **THEN** los elementos adaptan su tamaño y aprovechan el espacio disponible manteniendo todos los controles visibles y legibles

### Requirement: La ventana usa los controles nativos del sistema
La aplicación SHALL conservar las decoraciones nativas de su ventana y no dibujar controles propios para cerrar, minimizar, maximizar o entrar en pantalla completa. La disponibilidad y el comportamiento de estos controles SHALL seguir las convenciones del sistema operativo y del gestor de ventanas.

#### Scenario: Se abre la calculadora en una ventana normal
- **WHEN** se inicia la aplicación en modo ventana
- **THEN** el sistema muestra su barra de título y los controles nativos disponibles para cerrar, minimizar y maximizar o restaurar la ventana

#### Scenario: Se usa un control nativo de ventana
- **WHEN** el usuario activa un control nativo disponible
- **THEN** el sistema cierra, minimiza o maximiza/restaura la ventana según el control y sus convenciones
