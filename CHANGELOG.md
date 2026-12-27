# Changelog

Todos los cambios notables de **Brew** se documentan en este archivo.

## Sin publicar

- En Hyprland, Brew detecta la pantalla completa por monitor con `serde_json`. Se despide entre cenizas y regresa con una pose de vuelo independiente de la actividad anterior.

- Brew puede recorrer monitores contiguos y adaptarse al conectar o desactivar pantallas.
- El arrastre en Hyprland conserva la posición del puntero al cambiar de escala entre monitores. El agarre, el balanceo y la caída tienen transiciones más suaves.
- Se añadieron pruebas de arrastre, movimiento autónomo y disposición vertical de pantallas.

## [0.3.0] - 2026-12-21

### Novedades principales
- **Arrastrar y soltar (`src/grab.rs`, `drag`)**: ahora puedes mantener pulsado y mover a Brew por toda la pantalla. Al soltarlo cae con gravedad, rebote y compresión suave (`squash`). Usa el socket `/cursorpos` de Hyprland para seguimiento absoluto en capas Wayland, con fallback automático a coordenadas GTK.
- **Pase de pelota / bola de nieve entre zorritos (`src/ball.rs`)**: además de jugar solos, si sueltas a un Brew cerca de otro que esté jugando se unen en un *rally* real de pases con la misma pelota en vuelo.
- **Interacciones sociales al dormir (`src/social.rs`)**: si dejas caer un Brew junto a otro dormido, pueden **acurrucarse juntos con un corazón** (`siesta.webp` / `cuddle.png`) o el dormilón puede despertarse gruñón.
- **Modos de música mejorados (`src/music.rs`, `music_mode`)**:
  - `auto` (*Aleatorio*): elige entre los modos al detectar reproducción MPRIS.
  - `solo` (*Bailar*): baile y desplazamiento al ritmo.
  - `listen` (*Quietos*): se sienta a escuchar con **audífonos** y notas musicales.
  - `duo` (*En pareja*): las parejas se coordinan y bailan sincronizadas al ritmo.
- **Estilo individual por zorrito (`theme_1` .. `theme_4`)**: personaliza el tema de cada Brew por separado cuando tienes entre 2 y 4 activos.

### Panel de control (`panel/brew-panel`)
- Nuevas pestañas **`ESTILO DE: Brew 1..4`** que aparecen automáticamente según la cantidad de zorritos.
- Nuevo control deslizante de **Tamaño** (`35 %` – `100 %`).
- Nuevo interruptor **Arrastrar a Brew** (`drag`).
- Nuevo selector de modo de música (`Aleatorio`, `Bailar`, `Quietos`, `En pareja`).

### Documentación y pruebas
- Nuevas vistas previas y animaciones en `assets/`: `siesta.webp`, `cuddle.png`, `held.png`, `music.png` y `listen.png`.
- Pruebas unitarias en Rust para arrastre/clic corto (`grab`), formaciones musicales (`music`), rebotes y encuentros/pases (`social`).
- Actualizado `README.md` y `install.sh` con las nuevas claves de configuración (`music_mode`, `drag`).

---

## [0.2.0] - 2026-12-21

- Lanzamiento inicial público de **Brew** en Rust puro (0 crates externos) con GTK4, `gtk4-layer-shell` y Cairo.
- 4 estilos (`Automático`, `Otoñal`, `Winter`, `Azul`), hasta 4 zorritos simultáneos, reacciones al clic, baile básico MPRIS y panel GTK4 (`brew-panel`).
