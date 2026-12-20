# Historial de Cambios — df-decode

## `v1.1.0` (2026-12-20)

### Novedades de Arquitectura y Escritorio
- **Launcher Nativo en Rust (`df-decode-launcher`):** reemplaza la envoltura de Electron por un ejecutable nativo ligero construido con `eframe`/`egui` + `axum` + `tokio`, con tipografía Roboto e iconografía vectorial Font Awesome 6.
- **Servidor HTTP Local Embebido (`90xx` / `80xx`):** selecciona automáticamente un puerto libre (`9080–9099`, con respaldo `8080–8099`), sirve la aplicación 100% offline, expone `GET /health` y muestra la URL local y LAN.
- **Redirección al Navegador y Apertura de Archivos del Sistema:** al ejecutar df-decode desde el launcher (o abrir archivos `.dfx`, `.dfd` y `.dfdx` desde el sistema operativo mediante `?open=`), redirige automáticamente al navegador predeterminado.
- **Acceso Directo a Documentación:** enlaces directos en el launcher hacia la documentación oficial en GitHub.
- **Instaladores Actualizados:** nuevo instalador Windows x64 con **Inno Setup 6** (`df-decode-setup-1.1.0.exe`) y paquetes Linux `.deb` y `.rpm` nativos sin dependencias de Electron ni GTK3 (compatibles con Ubuntu 22.04/24.04/26.04+, Debian, Fedora, RHEL y openSUSE).
- **Integración Nativa Linux (`Team_Linux`):** soporte de URIs `file://` con codificación porcentual para abrir archivos desde gestores de escritorio, identificador Wayland/X11 (`app_id` / `StartupWMClass=df-decode`), iconos SVG + PNG en `hicolor`, opciones CLI (`--help`, `--version`) y apertura no bloqueante del navegador (`open::that_detached`).

### Correcciones de Calidad (QA)
- **Generador de Código (`js/codegen.js`):**
  - Detección de arreglos de solo lectura y propagación de parámetros de arreglo en subprogramas para Python, JavaScript y C++.
  - Corrección de precedencia unaria sobre potenciación en JavaScript (`-(2 ** 2)`).
  - Soporte de `LEN` sobre argumentos numéricos en Python (`len(str(x))`) y C++ (`dfd_str(x).length()`).
  - Envoltura segura de literales de cadena en concatenaciones C++ (`string(...)`).
  - Preservación de espacios en `print(..., sep="")` en Python, alcance post-ciclo y paso dinámico en `CICLOPARA` (JS/C++) e inferencia de cadenas en `LECTURA`.
- **Evaluador, Formato e Intérprete (`js/evaluator.js`, `js/dfd-format.js`, `js/interpreter.js`):**
  - Validación estructural de hojas y nodos en `parseDFX` con acotado seguro de `activeSheetIndex`.
  - Rechazo de subíndices vacíos o con coma colgante (`V(1,)`, `V(,1)`) y prevención de coerción numérica para `Infinity`/hexadecimales en `parseUserInputValue`.
  - Cancelación limpia de modales E/S (`onCancelIO`) al detener o reiniciar el intérprete.
- **Interfaz Web y Exportación (`js/app.js`, `index.html`, `tests.html`):**
  - Resolución completa de variables CSS (`--node-stroke`, `--node-text`, `--text-muted`, `--text-main`) al exportar SVG/PNG.
  - Persistencia inmediata del tema al cambiar `#theme-selector`, sincronización de historial Undo/Redo con `fileName` y ángulos, atajos completos (`Ctrl+F2`, `Alt+N`, `+`, `-`, `0`), optimización de `resize` y escape HTML en `tests.html`.
- **Pruebas:** suite ampliada a **37/37 pruebas unitarias y de integración aprobadas**.

---

## `v1.0.0` (2026-11-24)
- Lanzamiento inicial de `df-decode` como entorno web PWA y aplicación de escritorio: editor SVG automático, intérprete paso a paso con subprogramas recursivos y arreglos N-dimensionales, prueba de escritorio exportable a CSV, traductor multi-lenguaje y soporte `.dfx` / `.dfdx` / `.dfd`.
