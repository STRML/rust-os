# rust-OS

A minimal educational operating system written in Rust with a Windows 3.1-style GUI.

![rust-OS Demo](demo.png)

## Features

- **x86_64 kernel** running on QEMU
- **Windows 3.1-style GUI** with desktop, windows, and classic chrome
- **Cooperative multitasking** - authentic to the Win3.1 era
- **Built-in applications**: Notepad, File Browser, Settings, Minesweeper
- **RAM filesystem** for file storage

## Quick Start

### Prerequisites

- Rust nightly toolchain
- `cargo-bootimage` (`cargo install bootimage`)
- QEMU (`qemu-system-x86_64`)

### Build & Run

```bash
# Build the bootable image
cd kernel && cargo bootimage

# Run in QEMU
./tools/qemu-runner.sh
```

### Using Devcontainer

The project includes a devcontainer with all dependencies pre-installed:

```bash
# Open in VS Code with Remote Containers extension
code .
# Then "Reopen in Container"

# Or build manually
docker build -t rust-os .devcontainer
docker run -it --device=/dev/kvm rust-os
```

## Project Structure

```
rust-OS/
├── kernel/           # OS kernel source
│   └── src/
│       ├── main.rs       # Entry point
│       ├── serial.rs     # Debug output
│       ├── memory/       # Memory management
│       ├── interrupts/   # IDT, handlers
│       ├── drivers/      # Framebuffer, input
│       ├── scheduler/    # Cooperative scheduler
│       └── gui/          # Window manager, apps
├── tools/            # Build and test tools
├── tests/            # Verification tests
└── docs/plans/       # Design documentation
```

## Ralph-Wiggum Autonomous Development

This project is designed for autonomous development using the ralph-wiggum technique:

```bash
# Start the ralph loop
/ralph-loop "$(cat RALPH_LOOP.md)" --completion-promise "RALPH_LOOP_COMPLETE" --max-iterations 100
```

The loop will iterate until `./tools/verify.py --all` passes all verification layers.

## Verification

```bash
./tools/verify.py --all     # Run all verification layers
./tools/verify.py --quick   # Boot + app launch only
./tools/verify.py --layer 1 # Run specific layer
```

## License

MIT
