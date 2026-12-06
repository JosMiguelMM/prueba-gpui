//! Adaptador de escritorio: arranque, vista y componentes de GPUI.

mod componentes;
#[cfg(target_os = "linux")]
pub(crate) mod monitor_recursos;
mod ventana;
mod vista;

use gpui::{
    App, AppContext, AsyncApp, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size,
};
use vista::Calculadora;

/// Inicia GPUI y abre una ventana centrada con la vista de la calculadora.
/// Activa la aplicación cuando se abre la ventana y la cierra si la apertura falla.
pub fn iniciar() {
    ventana::aplicacion().run(|cx: &mut App| {
        let bounds = WindowBounds::Windowed(Bounds::centered(None, size(px(360.), px(520.)), cx));
        let apertura = cx.open_window(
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
        cx.spawn(async move |cx: &mut AsyncApp| {
            let resultado = apertura.await;
            cx.update(|app| match resultado {
                Ok(_) => app.activate(true),
                Err(error) => {
                    eprintln!("No se pudo abrir la ventana de la calculadora: {error}");
                    app.quit();
                }
            });
        })
        .detach();
    });
}
