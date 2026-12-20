use axum::{
    body::Body,
    extract::{Path as AxumPath, State},
    http::{header, HeaderValue, StatusCode},
    response::{IntoResponse, Json, Response},
    routing::get,
    Router,
};
use serde::Serialize;
use std::collections::HashMap;
use std::net::{SocketAddr, TcpListener};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::oneshot;

#[derive(Clone, Debug)]
pub struct LogEntry {
    pub time: String,
    pub level: String,
    pub message: String,
}

#[derive(Clone)]
pub struct PendingFile {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone)]
struct ServerState {
    web_root: PathBuf,
    port: u16,
    pending_files: Arc<Mutex<HashMap<String, PendingFile>>>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    app: &'static str,
    version: &'static str,
    port: u16,
}

pub struct ServerManager {
    pub web_root: PathBuf,
    pub running: Arc<Mutex<bool>>,
    pub port: Arc<Mutex<u16>>,
    pub logs: Arc<Mutex<Vec<LogEntry>>>,
    shutdown_tx: Arc<Mutex<Option<oneshot::Sender<()>>>>,
    pending_files: Arc<Mutex<HashMap<String, PendingFile>>>,
    next_file_id: Arc<Mutex<u64>>,
}

impl ServerManager {
    pub fn new() -> Self {
        let web_root = find_web_root();
        let mgr = Self {
            web_root: web_root.clone(),
            running: Arc::new(Mutex::new(false)),
            port: Arc::new(Mutex::new(9080)),
            logs: Arc::new(Mutex::new(Vec::new())),
            shutdown_tx: Arc::new(Mutex::new(None)),
            pending_files: Arc::new(Mutex::new(HashMap::new())),
            next_file_id: Arc::new(Mutex::new(1)),
        };
        mgr.add_log("INFO", &format!("Raiz web detectada: {}", web_root.display()));
        mgr
    }

    pub fn add_log(&self, level: &str, msg: &str) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let hh = (secs / 3600) % 24;
        let mm = (secs / 60) % 60;
        let ss = secs % 60;
        let time = format!("{:02}:{:02}:{:02}", hh, mm, ss);

        let mut logs = self.logs.lock().unwrap_or_else(|e| e.into_inner());
        if logs.len() >= 400 {
            logs.remove(0);
        }
        logs.push(LogEntry {
            time,
            level: level.to_string(),
            message: msg.to_string(),
        });
    }

    pub fn clear_logs(&self) {
        let mut logs = self.logs.lock().unwrap_or_else(|e| e.into_inner());
        logs.clear();
    }

    pub fn is_running(&self) -> bool {
        *self.running.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn current_port(&self) -> u16 {
        *self.port.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn has_tests(&self) -> bool {
        self.web_root.join("tests.html").is_file()
    }

    pub fn register_pending_file(&self, file_path: &Path) -> Result<String, String> {
        let bytes = std::fs::read(file_path)
            .map_err(|e| format!("No se pudo leer '{}': {}", file_path.display(), e))?;
        let file_name = file_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("diagrama.dfx")
            .to_string();

        let id = {
            let mut counter = self.next_file_id.lock().unwrap_or_else(|e| e.into_inner());
            let id = format!("f{}", *counter);
            *counter += 1;
            id
        };

        {
            let mut map = self.pending_files.lock().unwrap_or_else(|e| e.into_inner());
            map.insert(
                id.clone(),
                PendingFile {
                    file_name: file_name.clone(),
                    bytes,
                },
            );
        }

        self.add_log("INFO", &format!("Archivo preparado para abrir en navegador: {}", file_name));
        Ok(id)
    }

    pub fn start_server(&self) -> u16 {
        if self.is_running() {
            return self.current_port();
        }

        if !self.web_root.join("index.html").is_file() {
            self.add_log(
                "ERROR",
                &format!(
                    "No se encontro index.html en {}",
                    self.web_root.display()
                ),
            );
            return 0;
        }

        let (listener, port) = match bind_free_port() {
            Ok(res) => res,
            Err(err) => {
                self.add_log("ERROR", &format!("No se pudo reservar puerto TCP: {}", err));
                return 0;
            }
        };

        if let Err(err) = listener.set_nonblocking(true) {
            self.add_log("ERROR", &format!("Error configurando socket no bloqueante: {}", err));
            return 0;
        }

        *self.port.lock().unwrap_or_else(|e| e.into_inner()) = port;
        *self.running.lock().unwrap_or_else(|e| e.into_inner()) = true;

        let (tx, rx) = oneshot::channel::<()>();
        *self.shutdown_tx.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);

        let state = ServerState {
            web_root: self.web_root.clone(),
            port,
            pending_files: Arc::clone(&self.pending_files),
        };

        let running_flag = Arc::clone(&self.running);
        let logs_ref = Arc::clone(&self.logs);

        self.add_log(
            "OK",
            &format!("Servidor HTTP local iniciado en http://localhost:{}", port),
        );

        std::thread::spawn(move || {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .worker_threads(2)
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    *running_flag.lock().unwrap_or_else(|ex| ex.into_inner()) = false;
                    push_thread_log(&logs_ref, "ERROR", &format!("Fallo runtime Tokio: {}", e));
                    return;
                }
            };

            rt.block_on(async move {
                let tokio_listener = match tokio::net::TcpListener::from_std(listener) {
                    Ok(l) => l,
                    Err(e) => {
                        *running_flag.lock().unwrap_or_else(|ex| ex.into_inner()) = false;
                        push_thread_log(&logs_ref, "ERROR", &format!("Error creando listener async: {}", e));
                        return;
                    }
                };

                let app = Router::new()
                    .route("/health", get(handle_health))
                    .route("/api/pending-file/:id", get(handle_pending_file))
                    .route("/", get(handle_root))
                    .route("/*path", get(handle_static))
                    .with_state(state);

                let server = axum::serve(
                    tokio_listener,
                    app.into_make_service_with_connect_info::<SocketAddr>(),
                )
                .with_graceful_shutdown(async move {
                    let _ = rx.await;
                });

                if let Err(e) = server.await {
                    push_thread_log(&logs_ref, "ERROR", &format!("Servidor HTTP detenido con error: {}", e));
                }

                *running_flag.lock().unwrap_or_else(|ex| ex.into_inner()) = false;
            });
        });

        port
    }

    pub fn stop_server(&self) {
        if let Some(tx) = self.shutdown_tx.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = tx.send(());
        }
        *self.running.lock().unwrap_or_else(|e| e.into_inner()) = false;
        self.add_log("WARN", "Servidor HTTP local detenido.");
    }

    pub fn restart_server(&self) -> u16 {
        self.add_log("INFO", "Reiniciando servidor HTTP local...");
        self.stop_server();
        std::thread::sleep(std::time::Duration::from_millis(180));
        self.start_server()
    }
}

fn push_thread_log(logs: &Arc<Mutex<Vec<LogEntry>>>, level: &str, msg: &str) {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let time = format!("{:02}:{:02}:{:02}", (secs / 3600) % 24, (secs / 60) % 60, secs % 60);
    let mut guard = logs.lock().unwrap_or_else(|e| e.into_inner());
    if guard.len() >= 400 {
        guard.remove(0);
    }
    guard.push(LogEntry {
        time,
        level: level.to_string(),
        message: msg.to_string(),
    });
}

fn bind_free_port() -> Result<(TcpListener, u16), std::io::Error> {
    // Priorizar puertos 90xx (9080..=9099) y luego 80xx (8080..=8099)
    for port in (9080..=9099).chain(8080..=8099) {
        if let Ok(listener) = TcpListener::bind(("0.0.0.0", port)) {
            return Ok((listener, port));
        }
    }
    // Respaldo: puerto efimero asignado por el sistema operativo
    if let Ok(listener) = TcpListener::bind(("0.0.0.0", 0)) {
        let port = listener.local_addr()?.port();
        return Ok((listener, port));
    }
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let port = listener.local_addr()?.port();
    Ok((listener, port))
}

fn find_web_root() -> PathBuf {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.to_path_buf());
            candidates.push(dir.join("web"));
            if let Some(parent) = dir.parent() {
                candidates.push(parent.to_path_buf());
                candidates.push(parent.join("share").join("df-decode"));
                if let Some(gp) = parent.parent() {
                    candidates.push(gp.to_path_buf());
                    if let Some(ggp) = gp.parent() {
                        candidates.push(ggp.to_path_buf());
                    }
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.clone());
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.to_path_buf());
        }
    }
    #[cfg(unix)]
    {
        candidates.push(PathBuf::from("/opt/df-decode"));
        candidates.push(PathBuf::from("/usr/share/df-decode"));
    }

    for dir in &candidates {
        if dir.join("index.html").is_file() && dir.join("js").is_dir() {
            return dir.canonicalize().unwrap_or_else(|_| dir.clone());
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

async fn handle_health(State(state): State<ServerState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        app: "df-decode",
        version: "1.1.0",
        port: state.port,
    })
}

async fn handle_pending_file(
    State(state): State<ServerState>,
    AxumPath(id): AxumPath<String>,
) -> Response {
    let found = {
        let map = state.pending_files.lock().unwrap_or_else(|e| e.into_inner());
        map.get(&id).cloned()
    };

    let Some(file) = found else {
        return (StatusCode::NOT_FOUND, "Archivo no encontrado o expirado").into_response();
    };

    let encoded_name = percent_encode_ascii(&file.file_name);
    let mut resp = Response::new(Body::from(file.bytes));
    *resp.status_mut() = StatusCode::OK;
    resp.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("no-store"),
    );
    if let Ok(val) = HeaderValue::from_str(&encoded_name) {
        resp.headers_mut().insert("X-File-Name", val);
    }
    resp
}

async fn handle_root(State(state): State<ServerState>) -> Response {
    serve_file(&state.web_root, "index.html").await
}

async fn handle_static(
    State(state): State<ServerState>,
    AxumPath(req_path): AxumPath<String>,
) -> Response {
    let clean = req_path.trim_start_matches('/');
    let rel = if clean.is_empty() { "index.html" } else { clean };
    serve_file(&state.web_root, rel).await
}

async fn serve_file(web_root: &Path, rel_path: &str) -> Response {
    let candidate = web_root.join(rel_path);
    let Ok(canonical_root) = web_root.canonicalize() else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Raiz web invalida").into_response();
    };
    let Ok(canonical_file) = candidate.canonicalize() else {
        return (StatusCode::NOT_FOUND, "No encontrado").into_response();
    };

    if !canonical_file.starts_with(&canonical_root) || !canonical_file.is_file() {
        return (StatusCode::FORBIDDEN, "Acceso denegado").into_response();
    }

    let Ok(bytes) = tokio::fs::read(&canonical_file).await else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "Error leyendo archivo").into_response();
    };

    let mime = mime_for_path(&canonical_file);
    let mut resp = Response::new(Body::from(bytes));
    *resp.status_mut() = StatusCode::OK;
    resp.headers_mut()
        .insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    resp.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-cache"));
    resp
}

fn mime_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("ttf") => "font/ttf",
        Some("dfx") | Some("dfdx") => "application/json; charset=utf-8",
        Some("dfd") => "application/octet-stream",
        _ => "application/octet-stream",
    }
}

fn percent_encode_ascii(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}
