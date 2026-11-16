//! Núcleo de la calculadora: dominio y sesión sin dependencias de GPUI.
//!
//! La interfaz depende de la aplicación, y la aplicación depende del dominio.
//! Los tipos de GPUI quedan exclusivamente en el adaptador de escritorio.

pub mod aplicacion;
pub mod dominio;
