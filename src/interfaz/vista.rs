//! Vista GPUI que presenta la sesión y transforma eventos en acciones.

use gpui::{Context, Window, div, prelude::*, px, rgb};
use prueba_gpui::aplicacion::SesionCalculadora;

use super::componentes::{escala_visual, tecla};

/// Vista interactiva que conserva una única sesión de cálculo.
#[derive(Default)]
pub(super) struct Calculadora {
    /// Estado de aplicación independiente de los tipos de GPUI.
    sesion: SesionCalculadora,
}

impl Render for Calculadora {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let escala = escala_visual(
            f32::from(window.viewport_size().width),
            f32::from(window.viewport_size().height),
        );
        let pantalla = self.sesion.texto_pantalla().to_owned();
        let tamano_pantalla = if self.sesion.hay_error() { 16. } else { 32. };
        let contenido = div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(8. * escala))
            .p(px(16. * escala))
            .bg(rgb(0x202124))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .grid()
                    .grid_cols(4)
                    .grid_rows(7)
                    .gap(px(8. * escala))
                    .child(
                        div()
                            .col_span_full()
                            .w_full()
                            .h_full()
                            .min_h_0()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_lg()
                            .bg(rgb(0x111214))
                            .px(px(8. * escala))
                            .text_center()
                            .text_size(px(tamano_pantalla * escala))
                            .text_color(rgb(0xffffff))
                            .child(pantalla),
                    )
                    .child(tecla(
                        "C",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.limpiar();
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "(",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("(");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        ")",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar(")");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "÷",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("÷");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "7",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("7");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "8",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("8");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "9",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("9");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "×",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("×");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "4",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("4");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "5",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("5");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "6",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("6");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "−",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("−");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "1",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("1");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "2",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("2");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "3",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("3");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "+",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("+");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "√",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.calcular_raiz();
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "0",
                        2,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("0");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        ".",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar(".");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "%",
                        1,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.insertar("%");
                            cx.notify();
                        }),
                    ))
                    .child(tecla(
                        "=",
                        3,
                        escala,
                        cx.listener(|this, _, _, cx| {
                            this.sesion.calcular();
                            cx.notify();
                        }),
                    )),
            );
        super::ventana::decorar(contenido, window)
    }
}
