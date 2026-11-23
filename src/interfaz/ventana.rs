//! Selección del servidor gráfico y decoraciones delegadas por el compositor.

use gpui::{CursorStyle, Decorations, MouseButton, ResizeEdge, Window, div, prelude::*, px, rgb};

/// Respeta el tipo de sesión anunciado por Linux cuando su servidor está indicado.
pub(super) fn aplicacion() -> gpui::Application {
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    {
        use gpui::{GraphicalEnvironment, WindowingModes};
        let entorno = GraphicalEnvironment::detect();
        let presente = |valor: &Option<std::ffi::OsString>| {
            valor.as_ref().is_some_and(|valor| !valor.is_empty())
        };
        let modo = match std::env::var("XDG_SESSION_TYPE").as_deref() {
            Ok("x11") if presente(&entorno.x11_display) => WindowingModes::X11,
            Ok("wayland") if presente(&entorno.wayland_display) => WindowingModes::WAYLAND,
            _ => return gpui_platform::application(),
        };
        gpui_platform::linux(modo)
    }
    #[cfg(not(all(target_os = "linux", not(target_env = "ohos"))))]
    gpui_platform::application()
}

/// Proporciona controles de ventana cuando el compositor delega las decoraciones.
pub(super) fn decorar(contenido: gpui::Div, ventana: &Window) -> gpui::Div {
    let Decorations::Client { tiling } = ventana.window_decorations() else {
        return contenido;
    };

    let redimensionable = !ventana.is_maximized() && !ventana.is_fullscreen() && !tiling.is_tiled();
    if ventana.is_fullscreen() {
        return contenido;
    }

    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .bg(rgb(0x202124))
        .when(redimensionable, |marco| marco.p(px(5.)))
        .child(
            div()
                .h(px(32.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .text_color(rgb(0xffffff))
                .child(
                    div()
                        .flex_1()
                        .h_full()
                        .flex()
                        .items_center()
                        .px(px(8.))
                        .child("Calculadora")
                        .on_mouse_down(MouseButton::Left, |evento, ventana, _| {
                            if evento.click_count == 2 {
                                ventana.zoom_window();
                            } else {
                                ventana.start_window_move();
                            }
                        }),
                )
                .child(control("maximizar", "□", |ventana| ventana.zoom_window()))
                .child(control("cerrar", "×", |ventana| ventana.remove_window())),
        )
        .child(div().flex_1().min_h_0().child(contenido))
        .when(redimensionable, |marco| {
            // Las esquinas se dibujan después de los bordes para recibir el arrastre.
            marco.children([
                borde(ResizeEdge::Top),
                borde(ResizeEdge::Bottom),
                borde(ResizeEdge::Left),
                borde(ResizeEdge::Right),
                borde(ResizeEdge::TopLeft),
                borde(ResizeEdge::TopRight),
                borde(ResizeEdge::BottomLeft),
                borde(ResizeEdge::BottomRight),
            ])
        })
}

/// Crea un botón del marco que actúa al completar el clic.
fn control(id: &'static str, texto: &'static str, accion: fn(&mut Window)) -> impl IntoElement {
    div()
        .id(id)
        .px(px(9.))
        .cursor_pointer()
        .child(texto)
        .on_click(move |_, ventana, _| accion(ventana))
}

/// Asocia un borde o esquina con su cursor y la acción de redimensionar.
fn borde(lado: ResizeEdge) -> gpui::Div {
    let zona = div().absolute();
    let (zona, cursor) = match lado {
        ResizeEdge::Top => (
            zona.top_0().left_0().w_full().h(px(5.)),
            CursorStyle::ResizeUpDown,
        ),
        ResizeEdge::Bottom => (
            zona.bottom_0().left_0().w_full().h(px(5.)),
            CursorStyle::ResizeUpDown,
        ),
        ResizeEdge::Left => (
            zona.left_0().top_0().h_full().w(px(5.)),
            CursorStyle::ResizeLeftRight,
        ),
        ResizeEdge::Right => (
            zona.right_0().top_0().h_full().w(px(5.)),
            CursorStyle::ResizeLeftRight,
        ),
        ResizeEdge::TopLeft => (
            zona.top_0().left_0().size(px(9.)),
            CursorStyle::ResizeUpLeftDownRight,
        ),
        ResizeEdge::TopRight => (
            zona.top_0().right_0().size(px(9.)),
            CursorStyle::ResizeUpRightDownLeft,
        ),
        ResizeEdge::BottomLeft => (
            zona.bottom_0().left_0().size(px(9.)),
            CursorStyle::ResizeUpRightDownLeft,
        ),
        ResizeEdge::BottomRight => (
            zona.bottom_0().right_0().size(px(9.)),
            CursorStyle::ResizeUpLeftDownRight,
        ),
    };
    zona.cursor(cursor)
        .on_mouse_down(MouseButton::Left, move |_, ventana, cx| {
            cx.stop_propagation();
            ventana.start_window_resize(lado);
        })
}
