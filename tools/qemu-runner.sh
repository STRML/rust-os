#!/bin/bash
# QEMU runner for rust-OS
# Usage: ./tools/qemu-runner.sh [--debug] [--no-display]

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
KERNEL_DIR="$PROJECT_ROOT/kernel"

# Default options
DEBUG=false
NO_DISPLAY=false
SERIAL_FILE=""

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --debug)
            DEBUG=true
            shift
            ;;
        --no-display)
            NO_DISPLAY=true
            shift
            ;;
        --serial-file)
            SERIAL_FILE="$2"
            shift 2
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Find the bootimage
KERNEL_IMAGE="$PROJECT_ROOT/target/x86_64-unknown-none/debug/bootimage-rust-os-kernel.bin"

# Build if needed
if [[ ! -f "$KERNEL_IMAGE" ]]; then
    echo "Building kernel..."
    cd "$KERNEL_DIR"
    cargo bootimage
    cd "$PROJECT_ROOT"
fi

if [[ ! -f "$KERNEL_IMAGE" ]]; then
    echo "ERROR: Kernel image not found at $KERNEL_IMAGE"
    echo "Try running: cd kernel && cargo bootimage"
    exit 1
fi

# Base QEMU command
QEMU_ARGS=(
    -drive "format=raw,file=$KERNEL_IMAGE"
    -m 128M
    -no-reboot
    -no-shutdown
)

# Display options
if [[ "$NO_DISPLAY" == "true" ]]; then
    QEMU_ARGS+=(-display none)
else
    # Try SDL first, fall back to curses
    QEMU_ARGS+=(-display sdl 2>/dev/null || -display curses)
fi

# Serial output
if [[ -n "$SERIAL_FILE" ]]; then
    QEMU_ARGS+=(-serial "file:$SERIAL_FILE")
else
    QEMU_ARGS+=(-serial stdio)
fi

# Debug options
if [[ "$DEBUG" == "true" ]]; then
    QEMU_ARGS+=(-s -S)
    echo "Waiting for debugger on port 1234..."
fi

# Enable KVM if available
if [[ -e /dev/kvm ]]; then
    QEMU_ARGS+=(-enable-kvm)
fi

echo "Starting QEMU with image: $KERNEL_IMAGE"
exec qemu-system-x86_64 "${QEMU_ARGS[@]}"
