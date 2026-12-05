//! Presentación en línea y en texto plano del monitor de recursos.

use std::collections::BTreeMap;
use std::io::{self, IsTerminal, Stdout, Write};

use ratatui::backend::{Backend, ClearType, CrosstermBackend};
use ratatui::layout::{Constraint, Position, Rect, Size};
use ratatui::style::{Color, Style};
use ratatui::text::Line;
use ratatui::widgets::{Block, Row, Table};
use ratatui::{Frame, Terminal, TerminalOptions, Viewport};

const ALTO_PANEL: u16 = 10;
const TITULOS: [&str; 2] = ["Recurso", "Actual"];
const SIN_DATOS: &str = "Sin datos";

/// Permite actualizar la salida cuando hay una terminal con control de cursor.
pub(super) fn es_interactiva() -> bool {
    io::stdout().is_terminal() && std::env::var("TERM").as_deref() != Ok("dumb")
}

/// Conserva una región bajo la salida de Cargo y la adapta al tamaño de la terminal.
pub(super) struct Panel {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    dimensiones: Size,
    color: bool,
}

impl Panel {
    /// Reserva el bloque en la pantalla principal y conserva el historial anterior.
    pub(super) fn abrir() -> io::Result<Self> {
        let mut backend = CrosstermBackend::new(io::stdout());
        let dimensiones = backend.size()?;
        let area = reservar_area(&mut backend, dimensiones, 0)?;
        let terminal = Terminal::with_options(
            backend,
            TerminalOptions {
                viewport: Viewport::Fixed(area),
            },
        )?;
        let color = !std::env::var_os("NO_COLOR").is_some_and(|valor| !valor.is_empty());
        Ok(Self {
            terminal,
            dimensiones,
            color,
        })
    }

    /// Actualiza la tabla sin imprimir otra copia en el historial de la terminal.
    pub(super) fn mostrar(&mut self, titulo: &str, filas: &[(String, String)]) -> io::Result<()> {
        let dimensiones = self.terminal.size()?;
        if dimensiones != self.dimensiones {
            // En modo Inline, Ratatui borra toda la pantalla al reducir el ancho.
            // Reservamos el bloque desde el cursor y borramos solo desde su inicio.
            let desplazamiento = self.terminal.get_frame().area().height.saturating_sub(1);
            let mut backend = CrosstermBackend::new(io::stdout());
            let area = reservar_area(&mut backend, dimensiones, desplazamiento)?;
            self.terminal = Terminal::with_options(
                backend,
                TerminalOptions {
                    viewport: Viewport::Fixed(area),
                },
            )?;
            self.dimensiones = dimensiones;
        }
        self.terminal
            .draw(|marco| dibujar(marco, titulo, filas, self.color))?;
        Ok(())
    }
}

/// Reserva filas para la tabla y una última fila para el cursor del shell.
///
/// El desplazamiento indica cuántas filas del panel quedan por encima del cursor
/// cuando ya hay una tabla y cambia el tamaño de la terminal.
fn reservar_area<B: Backend>(
    backend: &mut B,
    dimensiones: Size,
    desplazamiento: u16,
) -> Result<Rect, B::Error> {
    let alto = ALTO_PANEL.min(dimensiones.height);
    if alto == 0 || dimensiones.width == 0 {
        return Ok(Rect::default());
    }
    let cursor = backend.get_cursor_position()?;
    let nuevas_filas = alto.saturating_sub(desplazamiento).saturating_sub(1);
    backend.append_lines(nuevas_filas)?;
    let filas_libres = dimensiones
        .height
        .saturating_sub(cursor.y.saturating_add(1));
    let desplazamiento_por_scroll = nuevas_filas.saturating_sub(filas_libres);
    let inicio = cursor
        .y
        .saturating_sub(desplazamiento_por_scroll)
        .saturating_sub(desplazamiento)
        .min(dimensiones.height - alto);
    backend.set_cursor_position(Position::new(0, inicio))?;
    backend.clear_region(ClearType::AfterCursor)?;
    Ok(Rect::new(0, inicio, dimensiones.width, alto))
}

/// Forma las filas del panel y reserva las métricas gráficas desde la primera muestra.
pub(super) fn filas(
    cpu: String,
    ram: Option<u64>,
    pico: Option<u64>,
    gpu: &BTreeMap<String, u64>,
) -> Vec<(String, String)> {
    let mut filas = vec![
        ("CPU".into(), cpu),
        ("RAM residente".into(), en_mb(ram)),
        ("Pico de RAM".into(), en_mb(pico)),
    ];
    for (sufijo, etiqueta) in [(" · VRAM", "VRAM"), (" · RAM gráfica (GTT)", "GTT")] {
        let anteriores = filas.len();
        for (nombre, bytes) in gpu {
            if let Some(dispositivo) = nombre.strip_suffix(sufijo) {
                filas.push((format!("{etiqueta} · {dispositivo}"), en_mb(Some(*bytes))));
            }
        }
        if filas.len() == anteriores {
            filas.push((etiqueta.into(), SIN_DATOS.into()));
        }
    }
    filas
}

/// Convierte bytes a MB decimales y distingue una ausencia de un cero real.
fn en_mb(bytes: Option<u64>) -> String {
    bytes.map_or_else(
        || SIN_DATOS.into(),
        |bytes| format!("{:.1} MB", bytes as f64 / 1_000_000.0).replace('.', ","),
    )
}

/// Dibuja el bloque y deja el cursor en una fila libre para el prompt.
fn dibujar(marco: &mut Frame, titulo: &str, filas: &[(String, String)], color: bool) {
    let area = marco.area();
    if area.is_empty() {
        return;
    }
    let altura = area.height.saturating_sub(1);
    let tabla = Rect::new(area.x, area.y, area.width, altura);
    marco.set_cursor_position(Position::new(area.x, tabla.bottom()));
    if altura < 3 {
        marco.render_widget(Line::from(titulo), tabla);
        return;
    }

    let normal = Style::default();
    let encabezado = if color {
        normal.fg(Color::LightCyan)
    } else {
        normal
    };
    let lectura = if color {
        normal.fg(Color::LightGreen)
    } else {
        normal
    };
    let pendiente = if color {
        normal.fg(Color::Gray)
    } else {
        normal
    };

    let capacidad = usize::from(altura.saturating_sub(3));
    let sobran = filas.len().saturating_sub(capacidad);
    let visibles = if sobran > 0 {
        capacidad.saturating_sub(1)
    } else {
        capacidad
    };
    let mut contenido: Vec<_> = filas
        .iter()
        .take(visibles)
        .map(|(etiqueta, valor)| {
            let estilo = if matches!(valor.as_str(), SIN_DATOS | "Midiendo…") {
                pendiente
            } else {
                lectura
            };
            Row::new([
                Line::from(etiqueta.as_str()),
                Line::styled(valor.as_str(), estilo).right_aligned(),
            ])
        })
        .collect();
    if sobran > 0 && capacidad > 0 {
        contenido.push(Row::new([
            Line::styled(format!("{} más", filas.len() - visibles), pendiente),
            Line::default(),
        ]));
    }
    let ancho_valor = 12.min(area.width.saturating_sub(4));
    let cabecera = Row::new([
        Line::styled(TITULOS[0], encabezado),
        Line::styled(TITULOS[1], encabezado).right_aligned(),
    ]);
    marco.render_widget(
        Table::new(
            contenido,
            [Constraint::Min(0), Constraint::Length(ancho_valor)],
        )
        .header(cabecera)
        .block(Block::bordered().title(Line::styled(titulo, encabezado))),
        tabla,
    );
}

/// Imprime una muestra en texto plano para archivos, tuberías y el modo de una sola muestra.
pub(super) fn imprimir(
    salida: &mut impl Write,
    titulo: &str,
    filas: &[(String, String)],
) -> io::Result<()> {
    let ancho = filas
        .iter()
        .map(|(etiqueta, _)| etiqueta.chars().count())
        .max()
        .unwrap_or(0)
        .max(TITULOS[0].len());
    writeln!(salida, "{titulo}")?;
    writeln!(salida, "{:<ancho$}  {:>12}", TITULOS[0], TITULOS[1])?;
    for (etiqueta, valor) in filas {
        writeln!(salida, "{etiqueta:<ancho$}  {valor:>12}")?;
    }
    salida.flush()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Cell;

    /// Compara dos muestras en una terminal normal y en una estrecha.
    #[test]
    fn conserva_el_panel_al_cambiar_las_lecturas() {
        let gpu = BTreeMap::from([
            ("AMD 0000:0e:00.0 · VRAM".into(), 4_300_000),
            ("AMD 0000:0e:00.0 · RAM gráfica (GTT)".into(), 46_100_000),
        ]);
        for ancho in [38, 74] {
            let mut backend = TestBackend::new(ancho, 16);
            let tamanio = backend.size().unwrap();
            let bloque = reservar_area(&mut backend, tamanio, 0).unwrap();
            let mut terminal = Terminal::with_options(
                backend,
                TerminalOptions {
                    viewport: Viewport::Fixed(bloque),
                },
            )
            .unwrap();
            let inicial = filas(
                "Midiendo…".into(),
                Some(18_100_000),
                Some(18_100_000),
                &BTreeMap::new(),
            );
            terminal
                .draw(|marco| dibujar(marco, "Consumo · PID 42", &inicial, true))
                .unwrap();
            let area_inicial = terminal.get_frame().area();
            let actual = filas("1,0 %".into(), Some(195_900_000), Some(195_900_000), &gpu);
            terminal
                .draw(|marco| dibujar(marco, "Consumo · PID 42", &actual, false))
                .unwrap();
            assert_eq!(terminal.get_frame().area(), area_inicial);

            let texto: String = terminal
                .backend()
                .buffer()
                .content()
                .iter()
                .map(|celda| celda.symbol())
                .collect();
            assert_eq!(texto.matches("Consumo · PID 42").count(), 1);
            assert!(texto.contains("1,0 %") && texto.contains("195,9 MB"));
            assert!(texto.contains("4,3 MB") && texto.contains("46,1 MB"));
            assert!(!texto.contains(SIN_DATOS));
        }
    }

    /// Acotar el nuevo bloque al estrechar la terminal conserva el texto de Cargo.
    #[test]
    fn redimensionar_conserva_el_texto_anterior_al_panel() {
        let mut backend = TestBackend::new(90, 24);
        backend.draw([(0, 0, &Cell::new("C"))].into_iter()).unwrap();
        backend.set_cursor_position(Position::new(0, 2)).unwrap();
        let dimensiones = backend.size().unwrap();
        let primero = reservar_area(&mut backend, dimensiones, 0).unwrap();

        backend.resize(38, 24);
        backend
            .draw([(0, primero.y, &Cell::new("X"))].into_iter())
            .unwrap();
        backend
            .set_cursor_position(Position::new(0, primero.bottom() - 1))
            .unwrap();
        let dimensiones = backend.size().unwrap();
        let segundo = reservar_area(&mut backend, dimensiones, primero.height - 1).unwrap();

        assert_eq!(segundo, Rect::new(0, 2, 38, ALTO_PANEL));
        assert_eq!(backend.buffer()[(0, 0)].symbol(), "C");
        assert_eq!(backend.buffer()[(0, segundo.y)].symbol(), " ");
    }

    /// La muestra para redirecciones conserva ceros reales y carece de secuencias ANSI.
    #[test]
    fn imprime_una_tabla_sin_secuencias_de_control() {
        let filas = filas("Midiendo…".into(), Some(0), None, &BTreeMap::new());
        let mut salida = Vec::new();
        imprimir(&mut salida, "Consumo · PID 42", &filas).unwrap();
        let texto = String::from_utf8(salida).unwrap();
        assert_eq!(texto.matches("Consumo · PID 42").count(), 1);
        assert!(texto.contains("0,0 MB"));
        assert!(texto.contains(SIN_DATOS));
        assert!(!texto.contains('\x1b'));
    }
}
