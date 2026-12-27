<div align="center">

<img src="panel/icon.png" alt="Brew icon" width="96" />

# Brew

**Tu zorrito compañero de escritorio para Wayland / Hyprland**

*Ligero, interactivo, escrito en **Rust** + GTK4 + `gtk4-layer-shell` + Cairo*

[![Version](https://img.shields.io/badge/version-0.3.0-b5a4ff)](CHANGELOG.md)
[![Rust](https://img.shields.io/badge/Rust-1.75%2B-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Wayland](https://img.shields.io/badge/Wayland-Hyprland-00d1b2?logo=linux&logoColor=white)](https://hyprland.org/)
[![GTK4](https://img.shields.io/badge/GTK-4-4A86CF?logo=gtk&logoColor=white)](https://gtk.org/)
[![Zero Crates](https://img.shields.io/badge/dependencies-0%20crates-8A2BE2)](#instalación)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

<br />

<img src="assets/Brew.webp" alt="Brew caminando animado" width="290" />

</div>

---

## ✨ ¿Qué es Brew?

**Brew** es una pequeña mascota interactiva para escritorios Wayland (probado en **Hyprland**). Vive en una ventana transparente diminuta (`layer-shell`) con textura suave, animaciones fluidas y un panel gráfico en GTK4 para personalizarlo en vivo.

### Características principales

- 🦊 **4 estilos / temas (y estilo individual por zorrito)**: `Automático`, `Otoñal`, `Winter` y `Azul` (`theme_1`..`theme_4` si usas varios). En modo automático, **Winter** (con gorrito navideño y bola de nieve) se activa en diciembre; el resto del año sigue tu fondo si tienes `~/.config/fondo-vivo/config.json`.
- 🐾 **Hasta 4 zorritos con vida social**: caminan, corren, saltan en arco, se sientan, duermen, **juegan y se pasan la pelota/bola de nieve** entre ellos, se saludan y pueden **acurrucarse juntos a dormir** con un corazón.
- 🖥️ **Varias pantallas**. Brew puede correr entre monitores contiguos. En Hyprland también puedes arrastrarlo entre pantallas con escalas distintas. Detecta los cambios de disposición sin reiniciar.
- ✋ **Arrastrar y soltar**: mantén pulsado para levantarlo y moverlo donde quieras (se balancea en el aire); al soltarlo cae con gravedad y un pequeño rebote.
- 💛 **Interactivo al hacer clic**: al tocarlo cambia de humor (`♥`, `!`, `?`, `z`). Si lo despiertas mientras duerme… **¡se enoja un ratito!**
- 🎵 **4 modos de reacción a la música**: detecta reproducción activa vía MPRIS (`busctl`) y te deja elegir entre `Aleatorio`, `Bailar`, `Quietos` (con **audífonos** y notas) o `En pareja` (sincronizados al ritmo).
- **Pantalla completa en Hyprland** — Brew se desvanece en cenizas en el monitor ocupado. Al salir, se reconstruye y alza el vuelo con alas y destellos.
- 🪶 **Ultraligero y nativo**: compilado en Rust puro enlazando directamente a las librerías del sistema, usando una ventana `layer-shell` flotante pequeña y eficiente.
- 🎛️ **Panel de control GTK4** (`brew-panel`): guarda y aplica los cambios en vivo automáticamente sin reiniciar.

> 📋 Mira todas las novedades de esta versión en el [CHANGELOG](CHANGELOG.md).

---

## 🖼️ Galería de Brew

### Estilos disponibles

<div align="center">

| Automático | Otoñal | Winter | Azul |
| :---: | :---: | :---: | :---: |
| <img src="panel/auto.png" alt="Estilo Automático" width="145" /> | <img src="panel/otoñal.png" alt="Estilo Otoñal" width="145" /> | <img src="panel/winter.png" alt="Estilo Winter" width="145" /> | <img src="panel/azul.png" alt="Estilo Azul" width="145" /> |
| Sigue la temporada o tu fondo | Cálido coral / carmesí | Blanco glaciar + gorrito | Cian / azul / índigo |

</div>

### Expresiones y reacciones al clic

<div align="center">
  <img src="assets/moods.png" alt="Reacciones y estados de ánimo de Brew" width="680" />
  <br />
  <sub>Cariñoso (<code>♥</code>) · Alerta (<code>!</code>) · Curioso (<code>?</code>) · Con sueño (<code>z</code>) · Gruñón si lo despiertas</sub>
</div>

### Nuevo en v0.3.0: arrastrar, acurrucarse y música

<div align="center">

| Al arrastrarlo | Escuchando música | Siesta en pareja |
| :---: | :---: | :---: |
| <img src="assets/held.png" alt="Brew sostenido en el aire al arrastrarlo" width="235" /> | <img src="assets/listen.png" alt="Brew con audífonos escuchando música" width="210" /> | <img src="assets/cuddle.png" alt="Dos Brews durmiendo juntos con un corazón" width="235" /> |
| Se balancea y rebota al soltarlo | Audífonos y notas musicales | Se acurrucan… o se despierta gruñón |

</div>

<div align="center">
  <img src="assets/music.png" alt="Modos de baile y audífonos de Brew" width="380" />
  <br />
  <sub>Modos musicales: baile individual (<code>solo</code>), audífonos tranquilos (<code>listen</code>) y baile sincronizado en pareja (<code>duo</code>).</sub>
</div>

### Vistas y animaciones de temporada

<div align="center">

| Invierno (360°) | Pelota otoñal | Bola de nieve |
| :---: | :---: | :---: |
| <img src="assets/default.png" alt="Brew Winter en varios ángulos" width="260" /> | <img src="assets/autumn.png" alt="Brew jugando con pelota otoñal" width="260" /> | <img src="assets/snow.png" alt="Brew jugando con bola de nieve" width="260" /> |

</div>

<div align="center">
  <img src="assets/temporada.png" alt="Comparativa de juguetes por temporada" width="380" />
  <br />
  <sub>En <code>Otoñal</code> juega con pelota cálida; en <code>Winter</code> cambia a gorrito navideño y bola de nieve.</sub>
</div>

---

## 🎬 Ejemplos en movimiento

<div align="center">

| Otoño jugando | Invierno con pelota | Nieve | Siesta en pareja |
| :---: | :---: | :---: | :---: |
| <img src="assets/autumn.webp" alt="Brew otoño animado" width="185" /> | <img src="assets/ball.webp" alt="Brew invierno con pelota animado" width="185" /> | <img src="assets/snow.webp" alt="Brew jugando con bola de nieve animado" width="185" /> | <img src="assets/siesta.webp" alt="Dos Brews durmiendo juntos animado" width="185" /> |

</div>

---

## 🎛️ Interfaz del panel de control

`brew-panel` incluye una interfaz oscura minimalista en GTK4 donde eliges estilo **global o por cada Brew (`1`–`4`)**, cantidad de zorritos, velocidad (`0,3×`–`2,5×`), tamaño (`35 %`–`100 %`), modo de reacción a la música, arrastrar y soltar, y si flota encima de las ventanas o solo en el escritorio.

<div align="center">
  <img src="assets/panel.png" alt="Interfaz de Brew Panel" width="420" />
</div>

---

## 📦 Requisitos

- Un compositor **Wayland** compatible con `wlr-layer-shell` (como **Hyprland** o **Sway**).
- **Rust** (`rustc` y `cargo`).
- Librerías del sistema: `gtk4`, `gtk4-layer-shell`, `cairo`, `glib-2.0`, `gio-2.0`, `gobject-2.0`.
- Para el panel gráfico: `python3`, `python-gobject` (`PyGObject`) y `gtk4`.
- Opcional (para reaccionar a la música): `busctl` (incluido en `systemd`) y un reproductor compatible con MPRIS.

### Instalar dependencias

<details>
<summary><b>Arch Linux / CachyOS</b></summary>

```bash
sudo pacman -S --needed rust gtk4 gtk4-layer-shell cairo python python-gobject
```

</details>

<details>
<summary><b>Debian / Ubuntu</b></summary>

```bash
sudo apt install cargo rustc libgtk-4-dev libgtk4-layer-shell-dev libcairo2-dev python3-gi gir1.2-gtk-4.0
```

</details>

<details>
<summary><b>Fedora</b></summary>

```bash
sudo dnf install rust cargo gtk4-devel gtk4-layer-shell-devel cairo-devel python3-gobject gtk4
```

</details>

---

## 🚀 Instalación

```bash
git clone https://github.com/BrianPerez22/brew.git
cd brew
chmod +x install.sh
./install.sh
```

El instalador se encarga de:
1. Compilar el binario optimizado en modo release (`~/.local/bin/brew`).
2. Copiar el panel gráfico y sus imágenes (`~/.local/share/brew/panel/`) y enlazar `~/.local/bin/brew-panel`.
3. Crear la entrada de escritorio (`Brew`) en `~/.local/share/applications/local.brian.BrewPanel.desktop`.
4. Generar una configuración inicial en `~/.config/zorrito/config.json` si no existe.

### Actualizar una instalación existente

```bash
cd brew
git pull
./install.sh
pkill -x brew || true
~/.local/bin/brew &
```

### Compilación manual (sin `install.sh`)

```bash
cargo build --release
./target/release/brew &
./panel/brew-panel
```

### Ejecutar pruebas

```bash
cargo test
```

---

## ▶️ Uso y autoinicio

Ejecutar Brew manualmente:

```bash
~/.local/bin/brew &
```

Abrir la interfaz de configuración:

```bash
~/.local/bin/brew-panel
```

### Interacciones rápidas

- **Clic corto** sobre Brew: cicla expresiones (`♥`, `!`, `?`, `z`), o lo despierta gruñón si dormía.
- **Mantener pulsado y arrastrar**: levántalo y muévelo libremente por el escritorio; al soltarlo cae con rebote.
- **Soltar cerca de otro Brew**:
  - Si el otro está **jugando**, se unen para pasarse la pelota / bola de nieve.
  - Si el otro está **durmiendo**, se acurrucan juntos o se despierta enojado.

### Autoinicio en Hyprland

En `hyprland.conf`:

```ini
exec-once = ~/.local/bin/brew
```

O en configuración Lua (`autostart.lua`):

```lua
hl.exec_cmd(os.getenv("HOME") .. "/.local/bin/brew")
```

---

## ⚙️ Configuración

Brew vigila y recarga automáticamente `~/.config/zorrito/config.json`:

```json
{
  "theme": "auto",
  "scale": 0.68,
  "speed": 1.0,
  "layer": "bottom",
  "opacity": 0.96,
  "show_sparkles": true,
  "roam_full_screen": true,
  "count": 1,
  "music": false,
  "music_mode": "auto",
  "drag": true
}
```

| Clave | Tipo | Por defecto | Descripción |
| :--- | :--- | :---: | :--- |
| `theme` | `string` | `"auto"` | Tema global: `"auto"`, `"otoñal"` (o `"rojo"`), `"winter"` o `"azul"` |
| `theme_1`..`theme_4` | `string` | *(opcional)* | Estilo individual para cada zorrito (sobrescribe `theme`) |
| `scale` | `number` | `0.68` | Tamaño del zorrito (`0.35` – `2.2`) |
| `speed` | `number` | `1.0` | Velocidad de movimiento y animación (`0.3` – `2.5`) |
| `layer` | `string` | `"bottom"` | `"bottom"` (solo escritorio) u `"overlay"` (encima de apps) |
| `opacity` | `number` | `0.96` | Opacidad general (`0.2` – `1.0`) |
| `show_sparkles` | `boolean` | `true` | Partículas suaves al correr o saltar |
| `roam_full_screen` | `boolean` | `true` | Permite saltos en arco por distintas alturas |
| `count` | `number` | `1` | Cantidad de zorritos simultáneos (`1` – `4`) |
| `drag` | `boolean` | `true` | Permite agarrar y arrastrar a Brew con el ratón |
| `music` | `boolean` | `false` | Activa la reacción al reproducir media MPRIS |
| `music_mode` | `string` | `"auto"` | `"auto"` (aleatorio), `"solo"` (bailar), `"listen"` (audífonos) o `"duo"` (en pareja) |

> **Tip:** si usas `theme: "auto"` fuera de diciembre y quieres sincronizar el color con tu fondo, Brew lee la clave `theme` (`"azul"` o `"rojo"`) de `~/.config/fondo-vivo/config.json`.

---

## 📁 Estructura del proyecto

```text
brew/
├── Cargo.toml
├── CHANGELOG.md
├── install.sh
├── LICENSE
├── src/
│   ├── main.rs      # Lógica, estados, configuración y renderizado Cairo
│   ├── ffi.rs       # Bindings FFI directos a GTK4 / layer-shell / Cairo
│   ├── ball.rs      # Juego con pelota / bola de nieve y pases entre zorritos
│   ├── screens.rs   # Monitores, coordenadas y movimiento entre pantallas
│   ├── grab.rs      # Arrastrar y soltar (Hyprland /cursorpos + gravedad/rebote)
│   ├── group.rs     # Coordinación de varios zorritos y detección MPRIS
│   ├── music.rs     # Modos musicales (solo, audífonos, duo sincronizado)
│   ├── social.rs    # Interacciones al soltar cerca de otro Brew (siesta / juego)
│   ├── paper.rs     # Ilustraciones procedurales y poses de temporada
│   └── preview.rs   # Utilidad para renderizar vistas previas PNG
├── panel/
│   ├── brew-panel   # Interfaz de configuración en GTK4 (Python)
│   └── *.png        # Icono y vistas previas de cada estilo
└── assets/          # Minifotos, capturas y WebP animados del README
```

---

## 🧹 Desinstalación

```bash
pkill -x brew || true
rm -f ~/.local/bin/brew ~/.local/bin/brew-panel ~/.local/share/applications/local.brian.BrewPanel.desktop
rm -rf ~/.local/share/brew ~/.config/zorrito
```

---

## 📄 Licencia

Distribuido bajo la licencia [MIT](LICENSE).
