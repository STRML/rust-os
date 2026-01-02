# Rust OS with Windows 3.1-Style GUI

## Overview

A minimal educational operating system written in Rust targeting QEMU x86_64, featuring a Windows 3.1-style graphical user interface with cooperative multitasking.

## Goals

1. **Educational** - Learn how kernels work (bootloader, memory management, interrupts)
2. **Retro GUI** - Windows 3.1 aesthetic with Program Manager, windowing system, and apps
3. **Autonomous Build** - Designed for ralph-wiggum loop execution with verifiable completion
4. **Runnable on macOS** - Boot in QEMU with no external dependencies

## Architecture

### Target Platform

- **Architecture**: x86_64
- **Emulator**: QEMU (`qemu-system-x86_64`)
- **Resolution**: 1024x768x32 (linear framebuffer)
- **Boot**: `bootloader` crate with `cargo bootimage`

### Kernel Design

```
┌─────────────────────────────────────────────────────┐
│                    Applications                      │
│  (Notepad, File Browser, Settings, Minesweeper)     │
├─────────────────────────────────────────────────────┤
│                  Window Manager                      │
│  (Windows, Desktop, Events, Rendering)              │
├─────────────────────────────────────────────────────┤
│              Cooperative Scheduler                   │
│  (Tasks, Yield, Context Switching)                  │
├─────────────────────────────────────────────────────┤
│                     Drivers                          │
│  (Framebuffer, PS/2 Keyboard, PS/2 Mouse, PIT)     │
├─────────────────────────────────────────────────────┤
│                   Core Kernel                        │
│  (GDT, IDT, Memory Management, Heap)                │
├─────────────────────────────────────────────────────┤
│                   Bootloader                         │
│  (bootloader crate - Multiboot2, Long Mode)         │
└─────────────────────────────────────────────────────┘
```

### Boot Sequence

1. BIOS/UEFI loads bootloader
2. Bootloader sets up long mode (64-bit), page tables
3. Kernel entry: initialize GDT, IDT
4. Initialize heap allocator (~16MB)
5. Initialize drivers: framebuffer, PS/2, PIT timer (100Hz)
6. Initialize cooperative scheduler
7. Spawn GUI task, enter scheduler loop

### Memory Layout

| Range | Size | Purpose |
|-------|------|---------|
| `0x0000_0000 - 0x0010_0000` | 1MB | Reserved (BIOS, VGA) |
| `0x0010_0000 - 0x0100_0000` | 15MB | Kernel code/data |
| `0x0100_0000 - 0x0200_0000` | 16MB | Kernel heap |
| `0x0200_0000+` | Variable | Framebuffer (mapped) |

### Cooperative Scheduler

Authentic Windows 3.1-style cooperative multitasking:

```rust
struct Task {
    id: TaskId,
    stack: Vec<u8>,           // 64KB per task
    context: TaskContext,     // Saved registers + IP
    state: TaskState,         // Ready, Running, Blocked
}

// Tasks yield explicitly
pub fn yield_now() {
    scheduler.switch_to_next();
}

// Main scheduler loop
loop {
    if let Some(task) = scheduler.next_ready_task() {
        task.run_until_yield();
    }
    process_interrupts();
}
```

- No preemption - apps must call `yield_now()`
- One misbehaving app freezes everything (historically accurate!)
- Interrupts queue events, don't preempt tasks

### Interrupt Handling

| IRQ | Source | Handler |
|-----|--------|---------|
| 0 | PIT Timer | Tick counter, GUI refresh trigger |
| 1 | Keyboard | Scancode → keypress → event queue |
| 12 | Mouse | PS/2 packets → mouse events → event queue |

## GUI System

### Window Manager

```rust
struct WindowManager {
    windows: Vec<Window>,      // Z-order: last = topmost
    focused: Option<WindowId>,
    desktop: Desktop,          // Background + icons
    dragging: Option<DragState>,
    resizing: Option<ResizeState>,
}

struct Window {
    id: WindowId,
    title: String,
    rect: Rect,                // x, y, width, height
    decorations: bool,         // Title bar, borders
    app: Box<dyn App>,
    dirty: bool,               // Needs repaint
}

trait App {
    fn handle_event(&mut self, event: AppEvent) -> AppResponse;
    fn render(&self, canvas: &mut Canvas);
}
```

### Windows 3.1 Visual Style

**Title bar**: 20px height, blue gradient, white text, system font

**Window buttons**:
- Minimize (▼), Maximize (▲), Close (×)
- 3D beveled appearance

**Borders**:
- 4px width
- Beveled gray (light top-left, dark bottom-right)

**Resize handles**: 8px corners and edges

### Rendering

- **Double-buffered**: Render to back buffer, flip to framebuffer
- **Dirty rectangles**: Only repaint changed regions
- **Painter's algorithm**: Render back-to-front by z-order

### Input Handling

**Mouse**:
- Click title bar → focus window + start drag
- Click borders/corners → start resize
- Click buttons → minimize/maximize/close
- Double-click desktop icons → launch apps

**Keyboard**:
- Alt+F4 → close focused window
- Alt+Tab → cycle window focus (stretch goal)

## Applications

### Program Manager (Shell)

- Desktop background: teal/cyan solid color
- Icon grid: 64x64 icons with labels
- Double-click to launch apps
- Default icons: Notepad, File Browser, Settings, Minesweeper

### Notepad

- Simple text editor with scrollable text area
- Menu bar: File (New, Open, Save), Edit (Cut, Copy, Paste)
- Monospace font, blinking cursor
- Files stored in RAM filesystem

### File Browser

- Tree view (left): folder hierarchy
- File list (right): files in selected folder
- Double-click `.txt` → open in Notepad
- Operations: Create folder, Delete, Rename

### Settings

- Desktop color picker (8 preset colors)
- Mouse speed slider
- "About" tab with OS info

### Minesweeper

- Classic 9x9 grid, 10 mines
- Left-click: reveal cell
- Right-click: flag/unflag
- Timer and mine counter
- Win/lose detection with dialog

### RAM Filesystem

```rust
struct RamFs {
    root: Directory,
}

struct Directory {
    name: String,
    entries: Vec<FsEntry>,
}

enum FsEntry {
    File { name: String, content: Vec<u8> },
    Dir(Directory),
}
```

Pre-populated:
- `/Documents/readme.txt`
- `/Documents/hello.txt`
- `/Games/` (empty folder)

## Project Structure

```
rust-OS/
├── .devcontainer/
│   ├── devcontainer.json
│   └── Dockerfile
├── .ralph-wiggum/           # Ralph plugin (bundled)
│   ├── hooks/
│   ├── commands/
│   └── scripts/
├── kernel/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs          # Entry, kernel init
│       ├── boot.rs          # Multiboot2 setup
│       ├── memory/
│       │   ├── mod.rs
│       │   ├── heap.rs      # Linked list allocator
│       │   └── paging.rs    # Page tables
│       ├── interrupts/
│       │   ├── mod.rs
│       │   ├── idt.rs       # IDT setup
│       │   └── handlers.rs  # IRQ handlers
│       ├── drivers/
│       │   ├── mod.rs
│       │   ├── framebuffer.rs
│       │   ├── keyboard.rs  # PS/2 keyboard
│       │   ├── mouse.rs     # PS/2 mouse
│       │   └── pit.rs       # Timer
│       ├── scheduler/
│       │   ├── mod.rs
│       │   ├── task.rs
│       │   └── context.rs   # Context switching
│       ├── fs/
│       │   └── ramfs.rs     # RAM filesystem
│       └── gui/
│           ├── mod.rs
│           ├── window_manager.rs
│           ├── window.rs
│           ├── desktop.rs
│           ├── widgets/
│           │   ├── mod.rs
│           │   ├── button.rs
│           │   ├── textbox.rs
│           │   ├── menu.rs
│           │   └── scrollbar.rs
│           ├── rendering/
│           │   ├── mod.rs
│           │   ├── canvas.rs
│           │   ├── font.rs
│           │   └── theme.rs
│           └── apps/
│               ├── mod.rs
│               ├── program_manager.rs
│               ├── notepad.rs
│               ├── file_browser.rs
│               ├── settings.rs
│               └── minesweeper.rs
├── tests/
│   ├── boot_test.py
│   ├── app_tests.py
│   ├── interaction_tests.py
│   └── screenshots/         # Reference images
├── tools/
│   ├── qemu-runner.sh
│   ├── screenshot.py
│   └── verify.py            # Main test orchestrator
├── Cargo.toml               # Workspace root
├── rust-toolchain.toml
└── RALPH_LOOP.md            # Ralph loop instructions
```

## Verification System

### Layer 1: Boot Tests

```python
def test_kernel_boots():
    """Boot QEMU, verify kernel initializes without panic."""
    # Timeout: 10s
    # Success: Serial output contains "GUI initialized"
    # Failure: Panic message or timeout
```

### Layer 2: App Launch Tests

```python
def test_all_apps_launch():
    """Double-click each icon, verify window appears."""
    for app in [NOTEPAD, FILE_BROWSER, SETTINGS, MINESWEEPER]:
        double_click(app.icon_position)
        assert window_appeared(app.title)
        close_window()
```

### Layer 3: Interaction Tests

```python
def test_notepad_workflow():
    """Open notepad, type text, save, reopen, verify."""
    boot_qemu()
    double_click(NOTEPAD_ICON)
    type_text("Hello, World!")
    click_menu("File", "Save")
    type_text("test.txt")
    press_enter()
    close_window()
    # Reopen and verify
    double_click(NOTEPAD_ICON)
    click_menu("File", "Open")
    select_file("test.txt")
    assert text_area_contains("Hello, World!")
```

### Layer 4: Visual Verification

```python
def verify_desktop():
    """Screenshot comparison with fuzzy matching."""
    screenshot = capture_qemu_framebuffer()
    # Verify key regions exist
    # Fuzzy hash comparison against reference
    # Tolerance for minor differences
```

### Test Harness

```bash
./tools/verify.py --all        # Run all layers
./tools/verify.py --quick      # Boot + app launch only
./tools/verify.py --visual     # Regenerate references
```

### Completion Signal

When all tests pass, `verify.py` outputs:

```
RALPH_LOOP_COMPLETE
```

This string signals ralph-wiggum to end the loop.

## Development Environment

### Devcontainer

**Dockerfile**:
- Base: `rust:latest`
- Rust nightly with `rust-src`, `llvm-tools-preview`
- `cargo-bootimage` for building bootable images
- QEMU for emulation
- Python 3 + Pillow for testing
- Xvfb for headless display

**devcontainer.json**:
- KVM passthrough for performance
- Xvfb auto-start for GUI testing
- Ralph-wiggum plugin bundled

### Build Commands

```bash
# Build bootable image
cargo bootimage

# Run in QEMU
./tools/qemu-runner.sh

# Run tests
./tools/verify.py --all
```

## Success Criteria

The OS is complete when:

1. **Boot**: Kernel boots to GUI desktop without panic
2. **Desktop**: Program Manager shows with 4 app icons
3. **Windows**: Can open, move, resize, close windows
4. **Notepad**: Can type, save, and reopen text files
5. **File Browser**: Can navigate folders, open files
6. **Settings**: Can change desktop color
7. **Minesweeper**: Playable game with win/lose detection
8. **Tests**: `./tools/verify.py --all` passes all layers
