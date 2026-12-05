//! Herramienta de diagnóstico en terminal para las instancias de la calculadora.

mod linux;
mod terminal;

use std::ffi::OsString;
use std::io::{self, Read};
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use linux::Proceso;

const OPCION_MONITOR: &str = "--monitor-recursos";
const OPCION_DESDE_APP: &str = "--desde-app";
const AYUDA: &str = "\
Uso: cargo run -- --monitor-recursos [--pid PID] [--intervalo SEGUNDOS] [--una-vez]

Muestra la CPU, la RAM y la memoria gráfica del proceso en MB.
  --pid PID              Por defecto, usa la calculadora más reciente.
  --intervalo SEGUNDOS   Segundos entre muestras (por defecto, 1).
  --una-vez              Imprime una sola muestra.
  --help                 Muestra esta ayuda.";

/// Conserva el proceso de diagnóstico y le avisa cuando termina la interfaz.
#[cfg(debug_assertions)]
pub(crate) struct MonitorDesarrollo(std::process::Child);

#[cfg(debug_assertions)]
impl MonitorDesarrollo {
    /// Ejecuta este mismo binario en modo monitor para medir solo la calculadora.
    pub(crate) fn iniciar() -> Option<Self> {
        use std::process::{self, Command, Stdio};

        if !terminal::es_interactiva() {
            return None;
        }

        let resultado = std::env::current_exe().and_then(|ejecutable| {
            Command::new(ejecutable)
                .args([OPCION_MONITOR, OPCION_DESDE_APP, "--pid"])
                .arg(process::id().to_string())
                .stdin(Stdio::piped())
                .spawn()
        });
        match resultado {
            Ok(monitor) => Some(Self(monitor)),
            Err(error) => {
                eprintln!("No se pudo iniciar el monitor de recursos. {error}");
                None
            }
        }
    }
}

#[cfg(debug_assertions)]
impl Drop for MonitorDesarrollo {
    fn drop(&mut self) {
        // wait cierra la tubería de entrada y espera a que el monitor salga.
        let _ = self.0.wait();
    }
}

/// Opciones del monitor independiente y del proceso iniciado por la aplicación.
struct Opciones {
    pid: Option<u32>,
    intervalo: Duration,
    una_vez: bool,
    desde_app: bool,
}

impl Opciones {
    /// Valida los argumentos y devuelve ninguna opción si se pidió ayuda.
    fn leer(mut argumentos: impl Iterator<Item = OsString>) -> Result<Option<Self>, String> {
        let mut opciones = Self {
            pid: None,
            intervalo: Duration::from_secs(1),
            una_vez: false,
            desde_app: false,
        };
        while let Some(argumento) = argumentos.next() {
            match argumento.to_str() {
                Some("--help" | "-h") => return Ok(None),
                Some("--una-vez") => opciones.una_vez = true,
                Some(OPCION_DESDE_APP) => opciones.desde_app = true,
                Some("--pid") => {
                    opciones.pid = Some(
                        argumentos
                            .next()
                            .and_then(|valor| valor.to_str()?.parse::<u32>().ok())
                            .filter(|pid| *pid > 0)
                            .ok_or("--pid debe ser un entero positivo")?,
                    );
                }
                Some("--intervalo") => {
                    opciones.intervalo = argumentos
                        .next()
                        .and_then(|valor| {
                            Duration::try_from_secs_f64(valor.to_str()?.parse().ok()?).ok()
                        })
                        .filter(|intervalo| !intervalo.is_zero())
                        .ok_or("--intervalo debe ser un número positivo y finito")?;
                }
                _ => {
                    return Err(format!(
                        "Opción desconocida {}",
                        argumento.to_string_lossy()
                    ));
                }
            }
        }
        Ok(Some(opciones))
    }
}

/// Atiende el modo monitor antes de inicializar GPUI.
pub(crate) fn ejecutar_argumentos() -> Option<ExitCode> {
    let mut argumentos = std::env::args_os().skip(1);
    if argumentos.next().as_deref()? != OPCION_MONITOR {
        return None;
    }
    Some(match Opciones::leer(argumentos) {
        Ok(None) => {
            println!("{AYUDA}");
            ExitCode::SUCCESS
        }
        Ok(Some(opciones)) => match monitorear(opciones) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        },
        Err(error) => {
            eprintln!("{error}\n{AYUDA}");
            ExitCode::from(2)
        }
    })
}

/// Toma muestras hasta que se cierre la calculadora o el usuario detenga el monitor.
fn monitorear(opciones: Opciones) -> Result<(), String> {
    let pid = opciones
        .pid
        .or_else(linux::pid_calculadora)
        .ok_or("Abre la calculadora y vuelve a ejecutar el monitor.")?;
    let proceso = Proceso::abrir(pid)
        .map_err(|error| format!("No se pudo leer el proceso {pid}. {error}"))?;
    let ticks_por_segundo = linux::ticks_por_segundo();
    let cierre = opciones.desde_app.then(vigilar_cierre);
    let mut anterior = None;
    let inicio = Instant::now();
    let interactivo = terminal::es_interactiva();
    if opciones.desde_app && !interactivo {
        return Ok(());
    }
    let mut panel = None;

    loop {
        let ahora = Instant::now();
        let muestra = match proceso.muestrear() {
            Ok(Some(muestra)) => muestra,
            Ok(None) => break,
            Err(error) => return Err(format!("No se pudo leer el proceso {pid}. {error}")),
        };
        let cpu = match (anterior, ticks_por_segundo) {
            (Some((instante, ticks)), Some(frecuencia)) => {
                let segundos = ahora.duration_since(instante).as_secs_f64();
                let porcentaje =
                    100.0 * muestra.ticks.saturating_sub(ticks) as f64 / (frecuencia * segundos);
                format!("{porcentaje:.1} %").replace('.', ",")
            }
            (_, None) => "Sin datos".into(),
            _ => "Midiendo…".into(),
        };
        anterior = Some((ahora, muestra.ticks));

        let gpu = proceso.memoria_gpu();
        if cierre
            .as_ref()
            .is_some_and(|aviso| aviso.try_recv() != Err(TryRecvError::Empty))
        {
            return Ok(());
        }
        let filas = terminal::filas(cpu, muestra.ram, muestra.pico_ram, &gpu);
        let cabecera = format!(
            "{} · PID {pid} · {} s",
            proceso.nombre(),
            inicio.elapsed().as_secs()
        );
        if opciones.una_vez || !interactivo {
            return terminal::imprimir(&mut io::stdout().lock(), &cabecera, &filas)
                .or_else(ignorar_tuberia_cerrada)
                .map_err(|error| error.to_string());
        }
        let panel = match &mut panel {
            Some(panel) => panel,
            None => panel.insert(
                terminal::Panel::abrir()
                    .map_err(|error| format!("No se pudo abrir el panel de consumo. {error}"))?,
            ),
        };
        let resultado = panel.mostrar(&cabecera, &filas);
        match resultado {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
            Err(error) => return Err(error.to_string()),
        }
        let pausa = opciones.intervalo.saturating_sub(ahora.elapsed());
        if let Some(aviso) = &cierre {
            if aviso.recv_timeout(pausa) != Err(RecvTimeoutError::Timeout) {
                return Ok(());
            }
        } else {
            thread::sleep(pausa);
        }
    }
    Ok(())
}

/// Espera el cierre de la entrada que el proceso de la calculadora mantiene abierta.
fn vigilar_cierre() -> Receiver<()> {
    let (aviso, cierre) = mpsc::channel();
    thread::spawn(move || {
        let _ = io::stdin().read(&mut [0]);
        let _ = aviso.send(());
    });
    cierre
}

/// Permite que el consumidor de una salida de texto cierre la tubería antes de terminar.
fn ignorar_tuberia_cerrada(error: io::Error) -> io::Result<()> {
    if error.kind() == io::ErrorKind::BrokenPipe {
        Ok(())
    } else {
        Err(error)
    }
}
