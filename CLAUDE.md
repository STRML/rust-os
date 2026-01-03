# rust-OS Development Notes

## Running QEMU

### IMPORTANT: QEMU invocation on macOS (QEMU 10.x)

Use `-machine q35 -pflash` instead of `-bios` for UEFI boot:

```bash
# CORRECT - works with QEMU 10.x on macOS
qemu-system-x86_64 \
    -machine q35 \
    -pflash /opt/homebrew/share/qemu/edk2-x86_64-code.fd \
    -cdrom target/rust-os.iso \
    -m 128M \
    -serial stdio

# INCORRECT - fails with "could not load PC BIOS" or "drive with bus=0 exists"
qemu-system-x86_64 \
    -bios /opt/homebrew/share/qemu/edk2-x86_64-code.fd \
    -cdrom target/rust-os.iso \
    ...
```

The `-bios` flag doesn't work properly with QEMU 10.x on macOS. Always use `-machine q35 -pflash` instead.

### Running with GUI display

For testing mouse and keyboard input interactively:

```bash
qemu-system-x86_64 \
    -machine q35 \
    -pflash /opt/homebrew/share/qemu/edk2-x86_64-code.fd \
    -cdrom target/rust-os.iso \
    -m 128M \
    -serial stdio
```

This opens a QEMU window. Move mouse in the window to test - you'll see `M:xx` messages on serial.

## Building

```bash
./tools/build-iso.sh
```

## Architecture

- Limine bootloader (UEFI)
- x86_64 kernel with interrupts (PIC 8259)
- PS/2 mouse and keyboard drivers
- Windows 3.1-style GUI

## Interrupt Notes

- IRQ0 (Timer): PIC_1_OFFSET + 0 = 32
- IRQ1 (Keyboard): PIC_1_OFFSET + 1 = 33
- IRQ12 (Mouse): PIC_1_OFFSET + 12 = 44

Mouse init disables interrupts to prevent the interrupt handler from stealing ACK bytes during PS/2 protocol initialization.
