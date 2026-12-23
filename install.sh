#!/usr/bin/env bash
# Convext installer. Works from a clone or directly:
#   curl -fsSL https://raw.githubusercontent.com/ensignalp/convext/main/install.sh | bash
set -euo pipefail

REPO_URL="${CONVEXT_REPO_URL:-https://github.com/ensignalp/convext.git}"
SRC_DIR="${HOME}/.local/share/convext-src"
BIN_DIR="${HOME}/.local/bin"
EXT_DIR="${HOME}/.local/share/nautilus-python/extensions"

say() { printf '\n==> %s\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1; }

have_nautilus_python() {
    compgen -G "/usr/lib*/nautilus/extensions-4/libnautilus-python.so" >/dev/null ||
        compgen -G "/usr/lib/*/nautilus/extensions-4/libnautilus-python.so" >/dev/null
}

# Prints the distribution's package name for a required tool.
package_for() {
    case "$1:$2" in
        cc:*) echo gcc ;;
        nautilus-python:apt | nautilus-python:zypper) echo python3-nautilus ;;
        nautilus-python:*) echo nautilus-python ;;
        ffmpeg:dnf) echo ffmpeg-free ;;
        magick:apt | magick:pacman) echo imagemagick ;;
        magick:*) echo ImageMagick ;;
        pdftotext:pacman) echo poppler ;;
        pdftotext:zypper) echo poppler-tools ;;
        pdftotext:*) echo poppler-utils ;;
        libreoffice:pacman) echo libreoffice-fresh ;;
        pandoc:dnf | pandoc:pacman) echo pandoc-cli ;;
        notify-send:apt) echo libnotify-bin ;;
        notify-send:zypper) echo libnotify-tools ;;
        notify-send:*) echo libnotify ;;
        *) echo "$1" ;;
    esac
}

find_missing() {
    MISSING=()
    local tool
    for tool in git curl cc ffmpeg pdftotext libreoffice pandoc notify-send; do
        have "$tool" || MISSING+=("$tool")
    done
    have magick || have convert || MISSING+=(magick)
    have_nautilus_python || MISSING+=(nautilus-python)
}

install_packages() {
    say "[1/4] Gerekli araçlar kontrol ediliyor"
    find_missing
    if [ ${#MISSING[@]} -eq 0 ]; then
        echo "Hepsi kurulu."
        return
    fi
    echo "Eksik: ${MISSING[*]}"

    local manager install
    if have dnf; then
        manager=dnf install="dnf install -y"
    elif have apt-get; then
        manager=apt install="apt-get install -y"
    elif have pacman; then
        manager=pacman install="pacman -S --needed --noconfirm"
    elif have zypper; then
        manager=zypper install="zypper --non-interactive install"
    else
        echo "Paket yöneticisi tanınmadı; eksik araçları elle kurun."
        return
    fi

    local sudo=""
    [ "$(id -u)" -eq 0 ] || sudo=sudo
    if [ "$manager" = apt ]; then $sudo apt-get update </dev/null || true; fi
    # One by one, so that a single unavailable package does not block the rest.
    local tool
    for tool in "${MISSING[@]}"; do
        # shellcheck disable=SC2086
        $sudo $install "$(package_for "$tool" "$manager")" </dev/null || true
    done
}

ensure_rust() {
    say "[2/4] Rust kontrol ediliyor"
    if ! have cargo && [ -f "${HOME}/.cargo/env" ]; then
        # shellcheck disable=SC1091
        . "${HOME}/.cargo/env"
    fi
    # Edition 2024 needs Rust 1.85; distribution packages can be older.
    local minor=0
    if have cargo; then
        minor="$(cargo --version | sed -E 's/^cargo 1\.([0-9]+).*/\1/')"
    fi
    if [ "$minor" -lt 85 ]; then
        echo "Rust rustup ile kuruluyor..."
        curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs |
            RUSTUP_INIT_SKIP_PATH_CHECK=yes sh -s -- -y --profile minimal
        # shellcheck disable=SC1091
        . "${HOME}/.cargo/env"
    fi
    cargo --version
}

build() {
    say "[3/4] Convext derleniyor"
    if [ -f Cargo.toml ] && [ -f assets/convext_menu.py ]; then
        WORK_DIR="$PWD"
    else
        rm -rf "$SRC_DIR"
        git clone --quiet --depth 1 "$REPO_URL" "$SRC_DIR"
        WORK_DIR="$SRC_DIR"
    fi
    (cd "$WORK_DIR" && CARGO_TARGET_DIR="$WORK_DIR/target" cargo build --release --locked </dev/null)
}

install_files() {
    say "[4/4] Dosyalar kuruluyor"
    # Convext 1.x ran as a background service; 2.x starts only when needed.
    if [ -f "${HOME}/.config/systemd/user/convext.service" ]; then
        systemctl --user disable --now convext.service >/dev/null 2>&1 || true
    fi
    rm -f "${HOME}/.config/systemd/user/convext.service" \
        "${HOME}/.config/autostart/convext.desktop" \
        "${HOME}/.config/autostart/convext-daemon.desktop" \
        "${EXT_DIR}/citrus_selection_bridge.py"

    install -Dm755 "$WORK_DIR/target/release/convext" "$BIN_DIR/convext"
    install -Dm644 "$WORK_DIR/assets/convext_menu.py" "$EXT_DIR/convext_menu.py"
    # The build cache is large and not needed after installing.
    if [ "$WORK_DIR" = "$SRC_DIR" ]; then rm -rf "$SRC_DIR"; fi
}

main() {
    install_packages
    ensure_rust
    build
    install_files

    find_missing
    say "Convext kuruldu."
    if [ ${#MISSING[@]} -gt 0 ]; then
        echo "UYARI: şu araçlar hâlâ eksik, bunlara bağlı özellikler çalışmaz: ${MISSING[*]}"
    fi
    echo "Menüyü görmek için dosya yöneticisini yeniden başlatın: nautilus -q"
}

# Runs only after the whole script has been downloaded.
main "$@"
