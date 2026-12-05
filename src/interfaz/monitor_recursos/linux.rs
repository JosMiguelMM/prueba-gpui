//! Lectura de CPU, memoria residente y contadores gráficos de Linux.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use quick_xml::{Reader, escape::unescape, events::Event};

/// Una muestra de CPU acumulada y RAM, con las cantidades de memoria en bytes.
pub(super) struct Muestra {
    pub(super) ticks: u64,
    pub(super) ram: Option<u64>,
    pub(super) pico_ram: Option<u64>,
}

/// Un PID y su instante de inicio, que permiten detectar PID reutilizados.
pub(super) struct Proceso {
    pid: u32,
    ruta: PathBuf,
    nombre: String,
    inicio: u64,
}

impl Proceso {
    /// Identifica un proceso vivo y guarda su nombre.
    pub(super) fn abrir(pid: u32) -> io::Result<Self> {
        let ruta = Path::new("/proc").join(pid.to_string());
        let nombre = fs::read_to_string(ruta.join("comm"))?.trim_end().to_owned();
        let (inicio, _) = leer_stat(&ruta)?.ok_or(io::ErrorKind::NotFound)?;
        Ok(Self {
            pid,
            ruta,
            nombre,
            inicio,
        })
    }

    /// Devuelve el nombre que Linux publica para el proceso.
    pub(super) fn nombre(&self) -> &str {
        &self.nombre
    }

    /// Lee los contadores del mismo proceso mientras siga vivo.
    pub(super) fn muestrear(&self) -> io::Result<Option<Muestra>> {
        let Some((inicio, ticks)) = leer_stat(&self.ruta)? else {
            return Ok(None);
        };
        if inicio != self.inicio {
            return Ok(None);
        }
        let estado = match fs::read_to_string(self.ruta.join("status")) {
            Ok(estado) => estado,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        let campos = campos_proc(&estado);
        Ok(Some(Muestra {
            ticks,
            ram: campos
                .get("VmRSS")
                .and_then(|valor| memoria_en_bytes(valor)),
            pico_ram: campos
                .get("VmHWM")
                .and_then(|valor| memoria_en_bytes(valor)),
        }))
    }

    /// Combina contadores por dispositivo para AMD y NVIDIA, cuando están disponibles.
    pub(super) fn memoria_gpu(&self) -> BTreeMap<String, u64> {
        let mut memoria = memoria_amd(&self.ruta);
        // La consulta estructurada de NVIDIA incluye los procesos gráficos.
        if Path::new("/dev/nvidiactl").exists()
            && let Some(xml) =
                salida_comando("timeout", &["-k", "1", "2", "nvidia-smi", "-q", "-x"])
            && let Some(nvidia) = memoria_nvidia(&xml, self.pid)
        {
            memoria.extend(nvidia);
        }
        memoria
    }
}

/// Busca la calculadora más reciente entre los procesos que usan este binario.
pub(super) fn pid_calculadora() -> Option<u32> {
    salida_comando("pgrep", &["-x", "prueba-gpui"])?
        .lines()
        .filter_map(|linea| {
            let pid = linea.parse::<u32>().ok()?;
            let ruta = Path::new("/proc").join(linea);
            let argumentos = fs::read(ruta.join("cmdline")).ok()?;
            let primer_argumento = argumentos.split(|byte| *byte == 0).nth(1);
            // La interfaz y el monitor comparten el mismo nombre de ejecutable.
            if primer_argumento == Some(super::OPCION_MONITOR.as_bytes()) {
                return None;
            }
            let (inicio, _) = leer_stat(&ruta).ok()??;
            Some((inicio, pid))
        })
        .max()
        .map(|(_, pid)| pid)
}

/// Obtiene la frecuencia de los ticks que usa /proc para contabilizar la CPU.
pub(super) fn ticks_por_segundo() -> Option<f64> {
    let ticks = salida_comando("getconf", &["CLK_TCK"])?
        .trim()
        .parse::<u32>()
        .ok()?;
    (ticks > 0).then(|| f64::from(ticks))
}

/// Lee la salida UTF-8 de una herramienta del sistema cuando está disponible.
fn salida_comando(programa: &str, argumentos: &[&str]) -> Option<String> {
    let salida = Command::new(programa).args(argumentos).output().ok()?;
    if !salida.status.success() {
        return None;
    }
    String::from_utf8(salida.stdout).ok()
}

/// Lee el instante de inicio y la suma de los ticks de CPU del proceso.
fn leer_stat(proceso: &Path) -> io::Result<Option<(u64, u64)>> {
    let stat = match fs::read_to_string(proceso.join("stat")) {
        Ok(stat) => stat,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let ilegible = || io::Error::new(io::ErrorKind::InvalidData, "Contadores de /proc ilegibles");
    // El nombre es el único campo que puede incluir espacios y paréntesis.
    let (_, sufijo) = stat.rsplit_once(')').ok_or_else(ilegible)?;
    let campos: Vec<_> = sufijo.split_whitespace().collect();
    match campos.first() {
        Some(&("Z" | "X")) => return Ok(None),
        None => return Err(ilegible()),
        _ => {}
    }
    let entero = |indice| {
        campos
            .get(indice)
            .and_then(|valor: &&str| valor.parse::<u64>().ok())
            .ok_or_else(ilegible)
    };
    Ok(Some((entero(19)?, entero(11)? + entero(12)?)))
}

/// Separa el nombre y el valor de cada campo publicado por /proc.
fn campos_proc(texto: &str) -> HashMap<&str, &str> {
    texto
        .lines()
        .filter_map(|linea| linea.split_once(':'))
        .map(|(clave, valor)| (clave, valor.trim()))
        .collect()
}

/// Convierte las unidades del controlador y de /proc a bytes.
fn memoria_en_bytes(texto: &str) -> Option<u64> {
    let mut campos = texto.split_whitespace();
    let cantidad: u64 = campos.next()?.parse().ok()?;
    let escala = match campos.next() {
        None | Some("B") => 1,
        Some("kB" | "KiB") => 1024,
        Some("MiB") => 1024 * 1024,
        Some("MB") => 1_000_000,
        _ => return None,
    };
    cantidad.checked_mul(escala)
}

/// Suma la VRAM y la memoria gráfica del sistema de los clientes AMD.
fn memoria_amd(proceso: &Path) -> BTreeMap<String, u64> {
    let mut memoria = BTreeMap::new();
    let mut clientes = HashSet::new();
    if let Ok(descriptores) = fs::read_dir(proceso.join("fdinfo")) {
        for descriptor in descriptores.flatten() {
            if let Ok(texto) = fs::read_to_string(descriptor.path()) {
                let nombre = descriptor.file_name();
                acumular_amd(
                    &texto,
                    &nombre.to_string_lossy(),
                    &mut clientes,
                    &mut memoria,
                );
            }
        }
    }
    memoria
}

/// Cuenta una sola vez los descriptores que comparten un cliente DRM.
fn acumular_amd(
    texto: &str,
    descriptor: &str,
    clientes: &mut HashSet<(String, String)>,
    memoria: &mut BTreeMap<String, u64>,
) {
    let campos = campos_proc(texto);
    if campos.get("drm-driver") != Some(&"amdgpu") {
        return;
    }
    let dispositivo = campos.get("drm-pdev").copied().unwrap_or("");
    let cliente = campos.get("drm-client-id").copied().unwrap_or(descriptor);
    if !clientes.insert((dispositivo.into(), cliente.into())) {
        return;
    }
    let nombre = format!("AMD {dispositivo}");
    for (region, etiqueta) in [("vram", "VRAM"), ("gtt", "RAM gráfica (GTT)")] {
        let valor = campos
            .get(format!("drm-resident-{region}").as_str())
            .or_else(|| campos.get(format!("drm-memory-{region}").as_str()));
        if let Some(bytes) = valor.and_then(|valor| memoria_en_bytes(valor)) {
            *memoria
                .entry(format!("{} · {etiqueta}", nombre.trim_end()))
                .or_default() += bytes;
        }
    }
}

/// Información de una GPU mientras se lee el informe XML de NVIDIA.
#[derive(Default)]
struct Nvidia {
    nombre: String,
    memorias: Vec<Option<u64>>,
}

/// Extrae la memoria de las entradas del PID y conserva los límites entre GPUs.
fn memoria_nvidia(xml: &str, pid: u32) -> Option<BTreeMap<String, u64>> {
    let mut lector = Reader::from_str(xml);
    let mut gpu = Nvidia::default();
    let mut indice = 0;
    let mut pid_entrada = None;
    let mut memoria_entrada = None;
    let mut memoria = BTreeMap::new();

    loop {
        match lector.read_event().ok()? {
            Event::Start(etiqueta) => match etiqueta.name().as_ref() {
                b"product_name" => {
                    let texto = lector.read_text(etiqueta.name()).ok()?.decode().ok()?;
                    gpu.nombre = unescape(texto.trim()).ok()?.into_owned();
                }
                b"process_info" => {
                    pid_entrada = None;
                    memoria_entrada = None;
                }
                b"pid" => {
                    pid_entrada = lector
                        .read_text(etiqueta.name())
                        .ok()?
                        .decode()
                        .ok()?
                        .trim()
                        .parse()
                        .ok();
                }
                b"used_memory" => {
                    let texto = lector.read_text(etiqueta.name()).ok()?.decode().ok()?;
                    memoria_entrada = memoria_en_bytes(&texto);
                }
                _ => {}
            },
            Event::End(etiqueta) => match etiqueta.name().as_ref() {
                b"process_info" if pid_entrada == Some(pid) => gpu.memorias.push(memoria_entrada),
                b"gpu" => {
                    if !gpu.memorias.is_empty()
                        && let Some(total) = gpu.memorias.iter().copied().sum::<Option<u64>>()
                    {
                        let nombre = if gpu.nombre.is_empty() {
                            "NVIDIA"
                        } else {
                            &gpu.nombre
                        };
                        memoria.insert(format!("{nombre} (GPU {indice}) · VRAM"), total);
                    }
                    indice += 1;
                    gpu = Nvidia::default();
                }
                _ => {}
            },
            Event::Eof => return Some(memoria),
            _ => {}
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// El parser distingue la RAM residente, los ceros reales y los valores ausentes.
    #[test]
    fn convierte_memoria_a_bytes() {
        assert_eq!(memoria_en_bytes("158944 kB"), Some(162_758_656));
        assert_eq!(memoria_en_bytes("0 MiB"), Some(0));
        assert_eq!(memoria_en_bytes("N/A"), None);
    }

    /// Comprueba que los descriptores compartidos no duplican la VRAM ni la GTT.
    #[test]
    fn suma_clientes_amd_sin_duplicarlos() {
        let datos = "drm-driver:\tamdgpu\ndrm-pdev:\t0000:0e:00.0\ndrm-client-id:\t7\n\
                     drm-resident-vram:\t4 MiB\ndrm-memory-vram:\t6 MiB\ndrm-memory-gtt:\t8 KiB";
        let mut clientes = HashSet::new();
        let mut memoria = BTreeMap::new();
        acumular_amd(datos, "4", &mut clientes, &mut memoria);
        acumular_amd(datos, "5", &mut clientes, &mut memoria);
        assert_eq!(memoria["AMD 0000:0e:00.0 · VRAM"], 4 * 1024 * 1024);
        assert_eq!(memoria["AMD 0000:0e:00.0 · RAM gráfica (GTT)"], 8 * 1024);
    }

    /// Comprueba datos gráficos de NVIDIA por PID y GPU, incluidos los valores ausentes.
    #[test]
    fn lee_memoria_nvidia_por_pid_y_gpu() {
        let xml = r#"<nvidia_smi_log>
          <gpu><product_name>NVIDIA A &amp; B</product_name><processes>
            <process_info><pid>42</pid><type>G</type><used_memory>75 MiB</used_memory></process_info>
            <process_info><pid>43</pid><used_memory>200 MiB</used_memory></process_info>
          </processes></gpu>
          <gpu><product_name>NVIDIA B</product_name><processes>
            <process_info><pid>42</pid><used_memory>N/A</used_memory></process_info>
          </processes></gpu>
        </nvidia_smi_log>"#;
        let memoria = memoria_nvidia(xml, 42).unwrap();
        assert_eq!(memoria.len(), 1);
        assert_eq!(memoria["NVIDIA A & B (GPU 0) · VRAM"], 75 * 1024 * 1024);
        assert!(memoria_nvidia(xml, 44).unwrap().is_empty());
    }
}
