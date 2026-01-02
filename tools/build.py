#!/usr/bin/env python3
"""
Build script for rust-OS.
Compiles the kernel and creates a bootable disk image using bootloader.
"""

import subprocess
import sys
import os
from pathlib import Path

PROJECT_ROOT = Path(__file__).parent.parent
KERNEL_DIR = PROJECT_ROOT / "kernel"
TARGET_DIR = PROJECT_ROOT / "target"

def run_cmd(cmd, cwd=None, check=True):
    """Run a command and return the result."""
    print(f"Running: {' '.join(cmd)}")
    result = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if result.returncode != 0 and check:
        print(f"Command failed with code {result.returncode}")
        print(f"stdout: {result.stdout}")
        print(f"stderr: {result.stderr}")
        sys.exit(1)
    return result

def build_kernel():
    """Build the kernel binary."""
    print("\n=== Building kernel ===")

    # Build for x86_64-unknown-none target
    result = run_cmd([
        "cargo", "build",
        "--target", "x86_64-unknown-none",
    ], cwd=KERNEL_DIR)

    kernel_bin = TARGET_DIR / "x86_64-unknown-none" / "debug" / "rust-os-kernel"
    if not kernel_bin.exists():
        print(f"Kernel binary not found at {kernel_bin}")
        sys.exit(1)

    print(f"Kernel built: {kernel_bin}")
    return kernel_bin

def create_bootable_image(kernel_bin: Path):
    """Create bootable disk image using bootloader crate."""
    print("\n=== Creating bootable image ===")

    # The bootloader crate provides a CLI tool for this
    # First, check if bootloader-runner is available
    result = run_cmd(["cargo", "install", "--list"], check=False)

    output_image = TARGET_DIR / "x86_64-unknown-none" / "debug" / "rust-os.img"

    # Use objcopy to create raw binary, then prepend bootloader
    # For now, create a simple script that the devcontainer will run
    print("Note: Bootable image creation requires bootloader setup in devcontainer")
    print(f"Kernel binary ready at: {kernel_bin}")

    # Create a marker file to indicate kernel is built
    marker = TARGET_DIR / "kernel_built"
    marker.write_text(str(kernel_bin))

    return kernel_bin

def main():
    """Main build entry point."""
    print("rust-OS Build System")
    print("=" * 40)

    # Ensure we're in the right directory
    os.chdir(PROJECT_ROOT)

    # Build kernel
    kernel_bin = build_kernel()

    # Create bootable image
    create_bootable_image(kernel_bin)

    print("\n=== Build complete ===")
    print(f"Kernel: {kernel_bin}")
    print("\nTo run in QEMU (once bootloader image is created):")
    print("  ./tools/qemu-runner.sh")

if __name__ == "__main__":
    main()
