#!/usr/bin/env python3
"""
Screenshot capture utility for rust-OS testing.
Captures QEMU framebuffer via screendump or Xvfb screenshot.
"""

import argparse
import subprocess
import sys
import time
import os
from pathlib import Path

def capture_qemu_monitor(output_path: str, qemu_pid: int = None) -> bool:
    """Capture screenshot via QEMU monitor command."""
    # This requires QEMU to be started with -monitor unix:/tmp/qemu.sock
    sock_path = "/tmp/qemu-monitor.sock"
    if not os.path.exists(sock_path):
        return False

    try:
        # Send screendump command to QEMU monitor
        cmd = f'echo "screendump {output_path}" | socat - UNIX-CONNECT:{sock_path}'
        subprocess.run(cmd, shell=True, timeout=5)
        return os.path.exists(output_path)
    except Exception as e:
        print(f"QEMU monitor capture failed: {e}", file=sys.stderr)
        return False

def capture_xvfb(output_path: str) -> bool:
    """Capture screenshot from Xvfb display."""
    try:
        # Use scrot to capture the virtual display
        result = subprocess.run(
            ["scrot", output_path],
            env={**os.environ, "DISPLAY": ":99"},
            timeout=10,
            capture_output=True
        )
        return result.returncode == 0 and os.path.exists(output_path)
    except Exception as e:
        print(f"Xvfb capture failed: {e}", file=sys.stderr)
        return False

def wait_and_capture(output_path: str, delay: float = 2.0) -> bool:
    """Wait for GUI to stabilize, then capture."""
    print(f"Waiting {delay}s for GUI to stabilize...")
    time.sleep(delay)

    # Try QEMU monitor first, fall back to Xvfb
    if capture_qemu_monitor(output_path):
        print(f"Captured via QEMU monitor: {output_path}")
        return True

    if capture_xvfb(output_path):
        print(f"Captured via Xvfb: {output_path}")
        return True

    print("Failed to capture screenshot", file=sys.stderr)
    return False

def main():
    parser = argparse.ArgumentParser(description="Capture rust-OS screenshots")
    parser.add_argument("--save", "-o", default="screenshot.png",
                        help="Output file path")
    parser.add_argument("--delay", "-d", type=float, default=2.0,
                        help="Delay before capture (seconds)")
    parser.add_argument("--compare", "-c",
                        help="Reference image to compare against")
    args = parser.parse_args()

    success = wait_and_capture(args.save, args.delay)

    if success and args.compare:
        # Compare against reference using imagehash
        try:
            import imagehash
            from PIL import Image

            hash1 = imagehash.phash(Image.open(args.save))
            hash2 = imagehash.phash(Image.open(args.compare))
            diff = hash1 - hash2

            print(f"Image hash difference: {diff}")
            if diff > 10:  # Threshold for "different"
                print("WARNING: Screenshot differs significantly from reference")
                sys.exit(2)
            else:
                print("Screenshot matches reference (within tolerance)")
        except ImportError:
            print("imagehash not installed, skipping comparison")

    sys.exit(0 if success else 1)

if __name__ == "__main__":
    main()
