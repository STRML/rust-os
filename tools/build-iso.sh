#!/bin/bash
# Build rust-OS ISO with Limine bootloader
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
KERNEL_DIR="$PROJECT_ROOT/kernel"
TARGET_DIR="$PROJECT_ROOT/target"
LIMINE_DIR="/tmp/limine"

# Ensure nightly Rust toolchain is used (workaround for Homebrew Rust conflict)
export PATH="$HOME/.rustup/toolchains/nightly-aarch64-apple-darwin/bin:$PATH"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${GREEN}=== Building rust-OS ISO ===${NC}"

# Check if Limine is available
if [[ ! -d "$LIMINE_DIR" ]]; then
    echo -e "${YELLOW}Downloading Limine bootloader...${NC}"
    git clone --depth=1 --branch v8.x-binary https://github.com/limine-bootloader/limine.git "$LIMINE_DIR"
fi

# Build the kernel
echo -e "${GREEN}=== Building kernel ===${NC}"
cd "$KERNEL_DIR"
cargo build

KERNEL_BIN="$TARGET_DIR/x86_64-unknown-none/debug/rust-os-kernel"
if [[ ! -f "$KERNEL_BIN" ]]; then
    echo -e "${RED}ERROR: Kernel binary not found at $KERNEL_BIN${NC}"
    exit 1
fi
echo -e "${GREEN}Kernel built: $KERNEL_BIN${NC}"

# Create ISO directory structure
ISO_ROOT="$TARGET_DIR/iso_root"
rm -rf "$ISO_ROOT"
mkdir -p "$ISO_ROOT/boot"
mkdir -p "$ISO_ROOT/EFI/BOOT"

# Copy kernel
cp "$KERNEL_BIN" "$ISO_ROOT/boot/kernel"

# Copy Limine config (new Limine 8.x format)
cat > "$ISO_ROOT/boot/limine.conf" << 'EOF'
timeout: 0
verbose: yes
serial: yes

/rust-OS
    protocol: limine
    kernel_path: boot():/boot/kernel
EOF

# Copy Limine files for UEFI boot
cp "$LIMINE_DIR/BOOTX64.EFI" "$ISO_ROOT/EFI/BOOT/"
cp "$LIMINE_DIR/limine-bios.sys" "$ISO_ROOT/boot/"
cp "$LIMINE_DIR/limine-bios-cd.bin" "$ISO_ROOT/boot/"
cp "$LIMINE_DIR/limine-uefi-cd.bin" "$ISO_ROOT/boot/"

# Create the ISO
ISO_FILE="$TARGET_DIR/rust-os.iso"
echo -e "${GREEN}=== Creating ISO ===${NC}"
xorriso -as mkisofs -b boot/limine-bios-cd.bin \
    -no-emul-boot -boot-load-size 4 -boot-info-table \
    --efi-boot boot/limine-uefi-cd.bin \
    -efi-boot-part --efi-boot-image --protective-msdos-label \
    "$ISO_ROOT" -o "$ISO_FILE" 2>&1

echo -e "${GREEN}=== ISO created: $ISO_FILE ===${NC}"

# Test with QEMU
echo -e "${GREEN}=== Testing boot (60 seconds) ===${NC}"
rm -f /tmp/serial.log

# Find OVMF/EDK2 firmware (macOS vs Linux paths)
if [[ -f "/opt/homebrew/share/qemu/edk2-x86_64-code.fd" ]]; then
    OVMF_BIOS="/opt/homebrew/share/qemu/edk2-x86_64-code.fd"
elif [[ -f "/usr/local/share/qemu/edk2-x86_64-code.fd" ]]; then
    OVMF_BIOS="/usr/local/share/qemu/edk2-x86_64-code.fd"
elif [[ -f "/usr/share/qemu/OVMF.fd" ]]; then
    OVMF_BIOS="/usr/share/qemu/OVMF.fd"
elif [[ -f "/usr/share/OVMF/OVMF_CODE.fd" ]]; then
    OVMF_BIOS="/usr/share/OVMF/OVMF_CODE.fd"
else
    echo -e "${RED}ERROR: Could not find OVMF/EDK2 UEFI firmware${NC}"
    exit 1
fi

timeout 60 qemu-system-x86_64 \
    -bios "$OVMF_BIOS" \
    -cdrom "$ISO_FILE" \
    -m 128M \
    -display none \
    -serial file:/tmp/serial.log \
    -no-reboot \
    2>&1 || true

echo -e "${GREEN}=== Serial output ===${NC}"
cat /tmp/serial.log 2>/dev/null || echo "(no output)"

if grep -q "GUI initialized" /tmp/serial.log 2>/dev/null; then
    echo -e "${GREEN}=== SUCCESS: Boot verified ===${NC}"
else
    echo -e "${YELLOW}=== Boot verification pending ===${NC}"
fi
