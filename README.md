# mdv — Modern Terminal, Markdown & ClickUp Workspace (Rust)

Entorno de desarrollo ultraligero escrito **100% en Rust** (un único ejecutable nativo con todos los assets embebidos, sin Node.js ni Python) para **Windows**, **macOS (Apple Silicon & Intel)** y **WSL2 / Linux**. Combina una **Zona Principal donde conviven Terminales reales (`zsh` / WSL / Linux / PowerShell) y paneles de Markdown** en los mismos splits infinitos (con persistencia en segundo plano) junto a un **Panel Lateral con pestañas para Tareas de ClickUp + PRs de GitHub, Google Calendar y Gmail**.

---

## Instalación en Windows

### Opción 1: Instalador gráfico `.exe` (Recomendado)
Descarga y ejecuta **[`mdv-setup-x64.exe`](https://github.com/dmolinae/mdv/releases/latest/download/mdv-setup-x64.exe)** desde [GitHub Releases](https://github.com/dmolinae/mdv/releases/latest):
- Instala `mdv.exe` en tu cuenta sin requerir permisos de administrador (`%LOCALAPPDATA%\Programs\mdv`).
- Añade acceso directo en el **Menú Inicio**, comando `mdv` en tu `PATH` de usuario y desinstalador en Configuración de Windows.
- Registra **"Abrir en mdv"** en el menú contextual al hacer clic derecho sobre cualquier carpeta y en *"Abrir con"* para archivos `.md` / `.markdown`.
- Abre automáticamente tu distribución **WSL** en la carpeta del proyecto (o **PowerShell** si no hay ninguna distribución WSL instalada) y ofrece lanzar `mdv` al finalizar la instalación.

### Opción 2: Una línea en PowerShell
```powershell
irm https://raw.githubusercontent.com/dmolinae/mdv/main/install.ps1 | iex
```

---

## Instalación en macOS (Apple Silicon M1–M4 e Intel)

### Opción 1: Instalador gráfico `.pkg` (Recomendado)
Descarga **[`mdv-macos-universal.pkg`](https://github.com/dmolinae/mdv/releases/latest/download/mdv-macos-universal.pkg)** desde [GitHub Releases](https://github.com/dmolinae/mdv/releases/latest):
- Instala **`/Applications/mdv.app`** (binario Universal2 con ventana nativa `WKWebView`) y configura automáticamente el comando **`mdv`** en `/usr/local/bin/mdv` y `~/.local/bin/mdv`.
- Registra asociación *"Abrir con → mdv"* para archivos `.md` / `.markdown` y carpetas en Finder.
- *Nota de Gatekeeper (builds sin certificado Apple Developer ID):* la primera vez haz **clic derecho → Abrir** sobre el `.pkg` (o autorízalo en *Ajustes del Sistema → Privacidad y seguridad → Abrir de todos modos*).

### Opción 2: Imagen de disco `.dmg` (Arrastrar a Aplicaciones)
Descarga **[`mdv-macos-universal.dmg`](https://github.com/dmolinae/mdv/releases/latest/download/mdv-macos-universal.dmg)**, arrastra **`mdv.app`** a **`Applications`** y, al abrirla por primera vez, también enlazará automáticamente el comando `mdv` en `~/.local/bin/mdv`.

### Opción 3: Una línea en Terminal (instala `mdv.app` + CLI sin bloqueo de Gatekeeper)
```bash
curl -fsSL https://raw.githubusercontent.com/dmolinae/mdv/main/install.sh | bash
```

---

## Instalación en WSL2 / Linux

Descarga e instala el binario nativo precompilado (y si estás en WSL2, instala también `mdv.exe` en Windows para abrir la ventana nativa `WebView2` directamente desde WSL2):

```bash
curl -fsSL https://raw.githubusercontent.com/dmolinae/mdv/main/install.sh | bash
```

O compílalo localmente desde código fuente con Cargo:

```bash
git clone https://github.com/dmolinae/mdv.git ~/code/mdv
cd ~/code/mdv
./install.sh --local
```

Para actualizar a la última versión en Windows o WSL2 / Linux (también incluye **auto-actualizador integrado en 1 clic** dentro de la aplicación):

```bash
mdv --update
```

---

## Arquitectura del Workspace

```text
┌───────────────────────────────────────────┬──────────────────────────────────────────────┐
│  Barra superior nativa (WebView2 / App)   │  Home · Terminales · [Markdown] [Clickup |   │
│                                           │  Calendar | Mail | GitHub] · Tema · Fuente   │
├───────────────────────────────────────────┼──────────────────────────────────────────────┤
│                                           │  Pestaña 1: ClickUp + GitHub PRs (Alt+1)     │
│   ZONA PRINCIPAL (splits de paneles)      │   • Filtro por responsable, área o ID / URL  │
│   • Terminales y paneles Markdown en el   │   • Detección de git worktrees y estado PR   │
│     mismo árbol de splits (menú ⋯ mueve)  │   • 1 clic / Enter abre terminal de la tarea │
│   • Sesiones persistentes (daemon local)  ├──────────────────────────────────────────────┤
│   • Estado en vivo de Claude Code y chip  │  Pestaña 2: Google Calendar (Alt+2)          │
│     "Claude tocó un .md" → abrir al lado  │   • Clic en un evento: calendario + detalle  │
│   • Buscar en la terminal (Ctrl+Shift+F)  ├──────────────────────────────────────────────┤
│   • Buscador fuzzy de .md (Alt+M)         │  Pestaña 3: Gmail (Alt+3)                    │
│                                           │   • Clic en un correo: hilo, adjuntos, leído │
│                                           ├──────────────────────────────────────────────┤
│                                           │  Pestaña 4: GitHub (Alt+4)                   │
│                                           │   • Ramas abiertas por proyecto y estado PR  │
│                                           │   • Filtro Mías / Equipo + crear PR / Claude │
└───────────────────────────────────────────┴──────────────────────────────────────────────┘
```

### Características principales
- **Ventana nativa sin bordes en Windows (`WebView2`):** ventana Win32 propia con identidad e ícono nativo en Barra de Tareas y `Alt+Tab`, barra superior integrada con arrastre, redimensionado en bordes y controles `─` / `□` / `✕` (con fallback automático a Chrome/Edge `--app` si `WebView2` no está disponible).
- **Pestañas de espacio de trabajo integradas en el header (`Ctrl+Shift+T` / `⌘N`):** el botón `>_ Terminales` de la barra superior se expande hacia la derecha al abrir nuevas pestañas (sin quitar altura vertical a tus consolas), donde cada pestaña mantiene su propio árbol independiente de splits (terminales + paneles Markdown), con `0%` de consumo de render en segundo plano, indicadores de actividad de Claude por pestaña, renombrado con doble clic y restauración completa (incluyendo auto-resume de Claude en todas las pestañas tras actualizar o reiniciar).
- **Terminales reales y persistentes (`portable-pty` + `xterm.js`):** PTY nativo en Linux/WSL2 y ConPTY hacia `wsl.exe` / PowerShell en Windows. Al cerrar la ventana, el demonio por carpeta mantiene vivas tus sesiones para reconectar al instante al volver a ejecutar `mdv` (usa `mdv --stop` para detenerlo).
- **Indicador de estado para Claude Code:** detecta automáticamente procesos de Claude Code en cada terminal y muestra si está trabajando o esperando respuesta del usuario.
- **Tipografía y temas en vivo:** selector de tamaño en puntos (`6 pt` – `20 pt`), selector de fuente de terminal con detección automática de fuentes instaladas (`Iosevka Term`, `JetBrains Mono`, `Cascadia Code`, `Fira Code`, `MesloLGS NF`, `0xProto`, `Geist Mono`, etc.) y 4 temas (`Tokyo Night`, `GitHub Dark`, `Catppuccin`, `Claro`).
- **Markdown como panel junto a tus terminales:** un `.md` se abre como un panel más dentro de los splits (`terminal | markdown | terminal`); se puede redimensionar, cerrar y mover con el menú `⋯` de cada panel (las terminales además se maximizan), y el layout se restaura al reiniciar. Se abre desde el buscador `Alt+M`, haciendo clic en una ruta `.md` impresa en la terminal (`docs/PLAN.md`, `~/.claude/plans/x.md`) o desde el chip de Claude. El índice del documento es un desplegable en la cabecera del panel.
- **Visor Markdown enriquecido con Live-Reload:** carruseles ````carousel` + `<!-- slide -->`, diagramas **Mermaid** con zoom, fórmulas **KaTeX** (`$...$` / `$$...$$`), alertas GitHub (`[!NOTE]`, `[!TIP]`, `[!IMPORTANT]`, `[!WARNING]`, `[!CAUTION]`), resaltado de código y recarga instantánea al guardar en Vim / VS Code.
- **Modo Híbrido Local + Instabox:** combina terminales locales (WSL2 / PowerShell) con terminales remotas (`instabox ssh <box>`) en splits, detecta el directorio remoto en vivo para habilitar **"Nuevo Home"** y permite cambiar con `Alt+H` entre proyectos locales, sandboxes de Instabox y artifacts de agentes (`~/.gemini/.../brain`) con Live-Reload instantáneo sin instalar nada en la sandbox.
- **Selector interactivo de navegadores en enlaces de terminal:** al hacer clic en cualquier enlace dentro de una terminal (`https://...`, `http://...`, `localhost:<puerto>` u `OSC 8`, incluso cuando hace *wrap* en varias líneas), abre una ventana flotante que detecta todos los navegadores instalados en el sistema (Windows / Registro, WSL2, Linux y macOS) para elegir en cuál abrirlo (normal o ventana privada) o copiar la URL.
- **Chip "Claude tocó un .md":** mdv lee los registros de Claude Code y, cuando Claude lee, edita o crea un `.md` en la carpeta de esa terminal, muestra un chip en su cabecera (`PLAN.md · editado`) y un aviso con botón *Abrir*. Nunca mueve tu layout solo.
- **Buscador rápido `Alt+M` (fuzzy):** busca por letras salteadas sobre todos los `.md` del Home (`docsplan` → `docs/PLAN.md`) con el motor [fzf](https://github.com/ajitid/fzf-for-js), resalta lo que coincide y filtra en el navegador sobre un índice precalentado en segundo plano. Con `Tab` cambia a **Explorar** para navegar carpetas del Home, de `~/.claude` y de `~/.gemini` (planes y artifacts generados por Claude y Gemini).
- **Buscar dentro de la terminal (`Ctrl+Shift+F`):** resalta coincidencias en todo el historial con contador, `Enter` / `Shift+Enter`, mayúsculas y regex; cada panel tiene su propia búsqueda.
- **Google Calendar y Gmail:** conecta tu cuenta una vez (Calendar en solo lectura; Gmail para leer y marcar como leído, nunca borra ni envía). Al presionar un **evento** se abre un diálogo con un calendario mensual y el detalle (Meet, asistentes, descripción); al presionar un **correo**, el hilo completo con adjuntos descargables y vista HTML aislada. Ambos tienen el botón *✦ Abrir con Claude* para abrir una terminal sobre ese tema. Avisos 15 y 2 minutos antes de cada evento y de correos nuevos (últimos 2 días), abajo a la derecha.
- **Sugerencia de Home:** si existe `~/Fintree` (o `~/fintree`) y todavía no tienes un Home guardado, al abrir mdv aparece un diálogo para configurarlo (con *Ahora no* y *No volver a preguntar*).
- **Pestaña GitHub unificada con ClickUp (`Alt+4` / `⌘4`):** muestra todas las ramas abiertas agrupadas por proyecto (combinando repositorios locales del workspace, ramas locales aún no subidas, `git worktrees` activos y repositorios remotos en GitHub), con cabeceras de proyecto colapsables, estado completo del PR asociado (`PR Abierto`, `Draft`, `Aprobado`, `Cambios`, `Conflicto`, `Mergeado`, checks de CI y `+líneas/−líneas`) o acceso directo `+ Crear PR ↗` cuando aún no tiene PR. Incluye sub-pestañas para filtrar por **`Equipo`**, **`Mías`** o cualquier integrante, apertura de terminal con Claude sobre la rama y caché/autenticación unificada con los PRs mostrados en las tarjetas de ClickUp.
- **Integración con ClickUp, Etiquetas y GitHub PRs:** conecta tu Personal API Token (`pk_...`), filtra tareas por responsable, área o etiqueta, agrupa por estado, asignado o creador (con cabeceras de grupo colapsables en 1 clic), visualiza y edita etiquetas (`tags`) del Space directamente desde cada card (quitar con un clic, buscar existentes o crear etiquetas nuevas con selector de color), consulta el estado de los PRs vinculados mediante la integración unificada de GitHub, detecta `git worktrees` locales asociados al código de la tarea y abre terminales con las variables `CLICKUP_TASK_ID`, `CLICKUP_TASK_CODE`, `CLICKUP_TASK_NAME` y `CLICKUP_TASK_URL` preconfiguradas.

---

## Uso por línea de comandos

```bash
# Abrir el workspace en la carpeta actual (reconecta a terminales activas si ya existían)
mdv

# Abrir un archivo Markdown (como panel a la derecha de la terminal principal) o una carpeta
mdv README.md
mdv ./docs

# Abrir dos archivos directamente en Split View (vertical u horizontal con --hz)
mdv README.md docs/arquitectura.md
mdv --hz README.md docs/arquitectura.md

# Leer Markdown temporal desde entrada estándar (pipe)
cat notas.md | mdv

# Abrir el worktree o carpeta actual como una pestaña nueva en la ventana activa de mdv (ideal para agentes IA)
mdv --new-tab
mdv -T ./otro-worktree

# Abrir una ventana limpia aislada, sin restaurar ni sobrescribir las pestañas guardadas
mdv --clean

# Abrir en ventana flotante (sin maximizar) o en una pestaña normal del navegador
mdv --windowed
mdv --browser

# Detener el demonio principal en segundo plano y cerrar las terminales activas
mdv --stop

# Actualizar mdv desde GitHub Releases
mdv --update
```

---

## Atajos de teclado (`?` dentro de la app)

> En macOS: `Alt+M` → `⌘O`, `Alt+1..4` → `⌘1..4`, `Ctrl+Shift+F` → `⌘⇧F`, mover panel → `⌘⌥⇧ + Flechas`.

### Terminales, Pestañas y Paneles
| Acción | Atajo |
| :--- | :--- |
| Nueva pestaña de espacio de trabajo | `Ctrl + Shift + T` (macOS `⌘N`) |
| Siguiente / anterior pestaña de espacio de trabajo | `Ctrl + Tab` / `Ctrl + Shift + Tab` o `Alt + ]` / `Alt + [` (macOS `⌃Tab` o `⌘⇧]` / `⌘⇧[`) |
| Mover foco entre paneles y zonas | `Alt + ← / ↓ / ↑ / →` (o `Alt + h / j / k / l`) |
| Cambiar pestaña lateral **ClickUp / Calendar / Mail / GitHub** | `Alt + 1` / `Alt + 2` / `Alt + 3` / `Alt + 4` (o `Alt + Shift + ← / →`) |
| Buscador rápido de Markdown (abre en un split nuevo; `Tab` = Explorar) | `Alt + M` (`Ctrl + P` fuera de la terminal; en la terminal pasa a Neovim) |
| Buscar dentro de la terminal | `Ctrl + Shift + F` |
| Mover el panel enfocado en esa dirección (y ajustar layout) | `Alt + Shift + H / J / K / L` (izq / abajo / arriba / der) · macOS `⌘⌥⇧ + Flechas` · o el botón `⋯` del panel |
| Mostrar / ocultar panel lateral derecho | `Alt + B` |
| Dividir panel a la derecha / abajo en la zona actual | `Ctrl + Alt + R` / `Ctrl + Alt + D` |
| Nueva terminal (se abre abajo o al lado según dónde haya más espacio) | `Alt + T` (macOS `⌘T`) |
| Forzar nuevo Split en la Zona de Terminales | `Alt + Shift + R` / `Alt + Shift + D` |
| Maximizar / restaurar terminal actual | `Ctrl + Shift + X` |
| Cerrar terminal o panel en foco | `Ctrl + Shift + W` / `Ctrl + Alt + W` |
| Copiar selección o pegar en terminal | `Clic derecho` · `Ctrl + Shift + C / V` |

### Panel Markdown (lectura estilo Vim)
| Acción | Atajo |
| :--- | :--- |
| Bajar / subir · Media página · Inicio / Final | `j` / `k` (`5j`) · `d` / `u` · `gg` / `G` |
| Siguiente / anterior encabezado · Slide de carrusel | `]]` / `[[` · `h` / `l` |
| Buscar en documento / siguiente / anterior / cerrar | `/` · `n` · `N` · `Esc` |
| Tamaño de letra `A+` / `A−` / restablecer | `+` · `-` · `0` |
| Recargar · Alternar ancho · Rotar tema | `r` · `w` · `c` |
| Volver a la terminal | `q` |

### Buscador `Alt+M`
| Acción | Atajo |
| :--- | :--- |
| Navegar resultados · Abrir · Abrir en panel nuevo | `↑` / `↓` (o `Ctrl + N / P`, `Ctrl + J / K`) · `Enter` · `Shift + Enter` |
| Cambiar entre Buscar y Explorar | `Tab` |
| Explorar: entrar a carpeta · subir de nivel | `Enter` · `←` o `⌫` (con el campo vacío) |

### Pestaña ClickUp
| Acción | Atajo |
| :--- | :--- |
| Moverse entre tareas | `j` / `k` |
| Cambiar sub-pestaña de responsable | `h` / `l` |
| Agrupar por estado / asignado / creador | `g` |
| Abrir o alternar terminal asociada a la tarea | `Enter` o `Clic` |
| Abrir tarea en el navegador (ClickUp) | `o` |
| Buscar / filtrar por ID o URL · Actualizar tareas | `/` · `r` |

### Pestaña GitHub
| Acción | Atajo |
| :--- | :--- |
| Moverse entre ramas | `j` / `k` |
| Filtrar entre **Equipo**, **Mías** o integrante del equipo | `h` / `l` |
| Alternar filtro de estado de PR (*Ramas abiertas* / *Con PR* / *Sin PR* / *Todas*) | `g` |
| Abrir o alternar terminal con Claude en el repo/worktree de la rama | `Enter` o `Clic` |
| Abrir PR o rama en GitHub | `o` |
| Buscar / filtrar por rama, proyecto, `#PR` o código `DEV-...` · Actualizar | `/` · `r` |

### Pestañas Calendar y Mail
| Acción | Atajo |
| :--- | :--- |
| Moverse entre eventos / correos | `j` / `k` |
| Abrir el diálogo de detalle | `Enter` o `Clic` |
| Abrir terminal con Claude sobre el evento / correo | `c` (o el botón *✦ Abrir con Claude* del diálogo) |
| Abrir en Google Calendar / Gmail · Buscar · Actualizar | `o` · `/` · `r` |

---

## Licencia

MIT © Daniel Molina
