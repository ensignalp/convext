#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# Convext — Tek Komutla Otomatik Kurulum Betiği (GNOME Dosyalar)
# ==============================================================================

REPO_URL="${CONVEXT_REPO_URL:-https://github.com/ensignalp/convext.git}"
INSTALL_SRC_DIR="${HOME}/.local/share/convext-src"
BIN_DIR="${HOME}/.local/bin"
NAUTILUS_EXT_DIR="${HOME}/.local/share/nautilus-python/extensions"

echo "================================================================"
echo "   🚀 Convext — Otomatik Kurulum Başlatılıyor                   "
echo "================================================================"

install_system_dependencies() {
    echo "[1/5] Sistem paketleri kontrol ediliyor..."
    if command -v dnf >/dev/null 2>&1; then
        sudo dnf install -y gcc git curl nautilus-python ffmpeg-free ImageMagick poppler-utils \
            libreoffice-writer libreoffice-calc libreoffice-impress libreoffice-pdfimport \
            pandoc-cli libnotify || true
    elif command -v apt-get >/dev/null 2>&1; then
        sudo apt-get update -y
        sudo apt-get install -y build-essential git curl python3-nautilus ffmpeg imagemagick \
            poppler-utils libreoffice-writer libreoffice-calc libreoffice-impress \
            libreoffice-pdfimport pandoc libnotify-bin || true
    elif command -v pacman >/dev/null 2>&1; then
        sudo pacman -S --needed --noconfirm base-devel git curl python-nautilus ffmpeg \
            imagemagick poppler libreoffice-fresh pandoc-cli libnotify || true
    elif command -v zypper >/dev/null 2>&1; then
        sudo zypper install -y gcc git curl python-nautilus ffmpeg ImageMagick poppler-tools \
            libreoffice pandoc libnotify-tools || true
    else
        echo "  [!] Paket yöneticisi algılanamadı, mevcut araçlar kullanılacak."
    fi
}

ensure_rust_toolchain() {
    echo "[2/5] Rust derleme ortamı (cargo) kontrol ediliyor..."
    if ! command -v cargo >/dev/null 2>&1; then
        if [ -f "${HOME}/.cargo/env" ]; then
            # shellcheck disable=SC1091
            source "${HOME}/.cargo/env"
        fi
    fi

    if ! command -v cargo >/dev/null 2>&1; then
        echo "  -> Rust bulunamadı, rustup ile otomatik kuruluyor..."
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        # shellcheck disable=SC1091
        source "${HOME}/.cargo/env"
    fi
}

prepare_source_directory() {
    echo "[3/5] Kaynak kod hazırlanıyor..."
    if [ -f "./Cargo.toml" ] && [ -f "./assets/convext_menu.py" ]; then
        WORK_DIR="$(pwd)"
        echo "  -> Yerel proje dizini algılandı: ${WORK_DIR}"
    else
        echo "  -> Proje GitHub üzerinden indiriliyor: ${REPO_URL}"
        rm -rf "${INSTALL_SRC_DIR}"
        git clone --depth 1 "${REPO_URL}" "${INSTALL_SRC_DIR}"
        WORK_DIR="${INSTALL_SRC_DIR}"
    fi
}

build_and_install_binary() {
    echo "[4/5] Convext motoru (convext) derleniyor (Release)..."
    mkdir -p "${BIN_DIR}"
    (
        cd "${WORK_DIR}"
        cargo build --release
    )
    pkill -x "convext" >/dev/null 2>&1 || true
    pkill -x "citrus-daemon" >/dev/null 2>&1 || true
    rm -f "${BIN_DIR}/citrus-daemon"
    cp "${WORK_DIR}/target/release/convext" "${BIN_DIR}/convext"
    chmod +x "${BIN_DIR}/convext"
    echo "  -> Binary kuruldu: ${BIN_DIR}/convext"
}

install_nautilus_extension() {
    echo "[5/5] 'Convext Menü' sağ tık eklentisi kuruluyor..."
    mkdir -p "${NAUTILUS_EXT_DIR}"
    rm -f "${NAUTILUS_EXT_DIR}/citrus_selection_bridge.py"
    cp "${WORK_DIR}/assets/convext_menu.py" "${NAUTILUS_EXT_DIR}/convext_menu.py"
    echo "  -> Eklenti kuruldu: ${NAUTILUS_EXT_DIR}/convext_menu.py"
}

remove_old_service() {
    # Convext 1.x ran as a background service; 2.x starts only when needed.
    systemctl --user disable --now convext.service >/dev/null 2>&1 || true
    rm -f "${HOME}/.config/systemd/user/convext.service" \
        "${HOME}/.config/autostart/convext.desktop" \
        "${HOME}/.config/autostart/convext-daemon.desktop"
}

install_system_dependencies
ensure_rust_toolchain
prepare_source_directory
remove_old_service
build_and_install_binary
install_nautilus_extension

echo ""
echo "✅ Convext kuruldu. Menüyü görmek için Nautilus'u yeniden başlatın: nautilus -q"
echo "   Kaldırmak için: ./uninstall.sh"
