//! Componentes visuales y escalado compartidos por la interfaz GPUI.

use gpui::{
    App, ClickEvent, InteractiveElement, StatefulInteractiveElement, Window, div, prelude::*, px,
    rgb,
};

/// Construye una tecla interactiva con el estilo común de la calculadora.
pub(super) fn tecla(
    etiqueta: &'static str,
    columnas: u16,
    escala: f32,
    accion: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    estilo_tecla(etiqueta, columnas, escala)
        .id(etiqueta)
        .on_click(accion)
}

/// Construye un control visible que todavía no ejecuta una operación.
pub(super) fn tecla_inactiva(
    etiqueta: &'static str,
    columnas: u16,
    escala: f32,
) -> impl IntoElement {
    estilo_tecla(etiqueta, columnas, escala)
}

/// Aplica el estilo compartido de las teclas.
fn estilo_tecla(etiqueta: &'static str, columnas: u16, escala: f32) -> gpui::Div {
    div()
        .when(columnas > 1, |elemento| elemento.col_span(columnas))
        .h_full()
        .min_h_0()
        .min_w_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .border_1()
        .border_color(rgb(0x45474a))
        .bg(rgb(0x303236))
        .text_size(px(24. * escala))
        .text_color(rgb(0xffffff))
        .child(etiqueta)
}

/// Escala la tipografía y las separaciones según la dimensión limitante.
///
/// El mínimo mantiene legibilidad en la ventana mínima; el máximo evita
/// textos desproporcionados en pantallas grandes sin limitar la cuadrícula.
pub(super) fn escala_visual(ancho: f32, alto: f32) -> f32 {
    (ancho / 360.).min(alto / 520.).clamp(0.75, 3.)
}

#[cfg(test)]
mod tests {
    use super::escala_visual;

    /// Comprueba los tamaños compacto, mínimo, grande y de proporciones extremas.
    #[test]
    fn escala_se_adapta_a_la_dimension_limitante() {
        for (ancho, alto, esperado) in [
            (360., 520., 1.),
            (280., 400., 400. / 520.),
            (720., 1040., 2.),
            (1920., 1080., 1080. / 520.),
            (360., 2000., 1.),
            (4000., 4000., 3.),
        ] {
            assert!((escala_visual(ancho, alto) - esperado).abs() < 0.001);
        }
    }
}
