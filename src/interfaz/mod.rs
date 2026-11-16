//! Adaptador de escritorio: arranque, vista y componentes de GPUI.

mod componentes;
mod vista;

use gpui::{App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};
use gpui_platform::application;
use vista::Calculadora;

/// Inicia GPUI y abre una ventana centrada con la vista de la calculadora.
pub fn iniciar() {
    application().run(|cx: &mut App| {
        let bounds = WindowBounds::Windowed(Bounds::centered(None, size(px(360.), px(520.)), cx));
        let resultado = cx.open_window(
            WindowOptions {
                window_bounds: Some(bounds),
                window_min_size: Some(size(px(280.), px(400.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Calculadora".into()),
                    ..Default::default()
                }),
                is_resizable: true,
                is_minimizable: true,
                ..Default::default()
            },
            |_, cx| cx.new(|_| Calculadora::default()),
        );
        if let Err(error) = resultado {
            eprintln!("No se pudo abrir la ventana de la calculadora: {error}");
            cx.quit();
            return;
        }
        cx.activate(true);
    });
}
