#!/usr/bin/env bash
set -euo pipefail

REPO_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN_DIR="${HOME}/.local/bin"
SHARE_DIR="${HOME}/.local/share/brew"
APPS_DIR="${HOME}/.local/share/applications"
CFG_DIR="${HOME}/.config/zorrito"

echo "==> Compilando Brew en modo release..."
cd "$REPO_DIR"
cargo build --release

echo "==> Instalando binario y panel..."
mkdir -p "$BIN_DIR" "$SHARE_DIR/panel" "$APPS_DIR" "$CFG_DIR"
install -m 755 "$REPO_DIR/target/release/brew" "$BIN_DIR/brew"
cp -f "$REPO_DIR/panel/"* "$SHARE_DIR/panel/"
chmod 755 "$SHARE_DIR/panel/brew-panel"
ln -sf "$SHARE_DIR/panel/brew-panel" "$BIN_DIR/brew-panel"

if [[ ! -f "$CFG_DIR/config.json" ]]; then
    cat > "$CFG_DIR/config.json" <<'JSON'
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
JSON
    echo "==> Configuración inicial creada en $CFG_DIR/config.json"
fi

cat > "$APPS_DIR/local.brian.BrewPanel.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Brew
GenericName=Mascotas de escritorio
Comment=Personaliza tus zorritos, la música y la velocidad
Exec=${SHARE_DIR}/panel/brew-panel
Icon=${SHARE_DIR}/panel/icon.png
Terminal=false
Categories=Settings;DesktopSettings;
Keywords=zorrito;mascota;fox;winter;brew;
StartupWMClass=local.brian.BrewPanel
DESKTOP

echo ""
echo "✓ Brew instalado correctamente."
echo "  - Ejecutar mascota: $BIN_DIR/brew"
echo "  - Abrir panel:      $BIN_DIR/brew-panel (o busca \"Brew\" en tu lanzador)"
echo "  - Configuración:    $CFG_DIR/config.json"
