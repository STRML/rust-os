# Ralph Loop: Build rust-OS

## Goal

Build a minimal educational operating system in Rust with a Windows 3.1-style GUI. The OS must boot in QEMU x86_64 and include a working windowing system with applications.

## Success Criteria

Run `./tools/verify.py --all` and all 4 verification layers must pass:
1. **Boot**: Kernel boots without panic, outputs "GUI initialized"
2. **Apps**: Application infrastructure is in place
3. **Interactions**: User input handling works
4. **Visual**: Screenshot verification passes

When all layers pass, the script outputs `RALPH_LOOP_COMPLETE`.

## Completion Promise

Output this ONLY when `./tools/verify.py --all` passes all layers:
```
<promise>RALPH_LOOP_COMPLETE</promise>
```

**DO NOT output the promise until verification passes. DO NOT lie to exit the loop.**

---

## Implementation Phases

### Phase 1: Bootable Kernel (Priority: CRITICAL)

Create a minimal kernel that boots and prints to serial.

**Files to create:**
- `kernel/src/main.rs` - Kernel entry point with `#![no_std]`, `#![no_main]`
- `kernel/src/serial.rs` - Serial port output for debugging
- `kernel/src/panic.rs` - Panic handler

**Requirements:**
```rust
// kernel/src/main.rs
#![no_std]
#![no_main]

use bootloader::{entry_point, BootInfo};

entry_point!(kernel_main);

fn kernel_main(boot_info: &'static BootInfo) -> ! {
    // Initialize serial for debug output
    serial_println!("Kernel booting...");

    // TODO: Initialize GDT, IDT, memory, drivers

    serial_println!("GUI initialized");  // REQUIRED marker for tests!

    loop {
        x86_64::instructions::hlt();
    }
}
```

**Verification:**
```bash
cd kernel && cargo bootimage
./tools/verify.py --layer 1
```

### Phase 2: Memory Management

Set up heap allocation.

**Files:**
- `kernel/src/memory/mod.rs`
- `kernel/src/memory/heap.rs` - Linked list allocator
- `kernel/src/memory/paging.rs` - Page table setup

**Requirements:**
- Initialize physical memory manager from boot_info.memory_map
- Set up kernel heap at 0x0100_0000, size 16MB
- Implement GlobalAlloc using linked_list_allocator crate

### Phase 3: Interrupts

Set up IDT and interrupt handlers.

**Files:**
- `kernel/src/interrupts/mod.rs`
- `kernel/src/interrupts/idt.rs` - IDT setup
- `kernel/src/interrupts/handlers.rs` - Exception handlers

**Requirements:**
- Set up IDT with handlers for:
  - Division by zero
  - Breakpoint
  - Double fault (with separate stack)
  - Page fault
  - General protection fault
- Initialize PIC (8259) for hardware interrupts

### Phase 4: Drivers

Implement hardware drivers.

**Files:**
- `kernel/src/drivers/mod.rs`
- `kernel/src/drivers/framebuffer.rs` - Linear framebuffer graphics
- `kernel/src/drivers/keyboard.rs` - PS/2 keyboard
- `kernel/src/drivers/mouse.rs` - PS/2 mouse
- `kernel/src/drivers/pit.rs` - Programmable Interval Timer

**Framebuffer requirements:**
- Get framebuffer from boot_info
- Implement basic drawing: clear, pixel, rect, line
- Double buffering: render to back buffer, flip to front

**Keyboard requirements:**
- Handle IRQ1
- Decode scancodes using pc-keyboard crate
- Push key events to global event queue

**Mouse requirements:**
- Handle IRQ12
- Parse PS/2 mouse packets
- Track cursor position, button state
- Push mouse events to global event queue

**Timer requirements:**
- Configure PIT for 100Hz tick
- Increment global tick counter
- Used for cursor blink, animations

### Phase 5: Cooperative Scheduler

Implement Windows 3.1-style cooperative multitasking.

**Files:**
- `kernel/src/scheduler/mod.rs`
- `kernel/src/scheduler/task.rs` - Task struct
- `kernel/src/scheduler/context.rs` - Context switching

**Requirements:**
```rust
pub struct Task {
    id: TaskId,
    stack: Vec<u8>,        // 64KB stack
    context: TaskContext,
    state: TaskState,      // Ready, Running, Blocked
}

pub fn yield_now(); // Switch to next ready task
pub fn spawn(f: fn()) -> TaskId; // Create new task
```

### Phase 6: GUI Foundation

Build the windowing system.

**Files:**
- `kernel/src/gui/mod.rs`
- `kernel/src/gui/window_manager.rs` - Window management
- `kernel/src/gui/window.rs` - Window struct
- `kernel/src/gui/desktop.rs` - Desktop background + icons
- `kernel/src/gui/theme.rs` - Windows 3.1 colors and styles

**Window Manager requirements:**
```rust
pub struct WindowManager {
    windows: Vec<Window>,
    focused: Option<WindowId>,
    desktop: Desktop,
    dragging: Option<DragState>,
}

impl WindowManager {
    pub fn create_window(&mut self, title: &str, rect: Rect) -> WindowId;
    pub fn handle_event(&mut self, event: InputEvent);
    pub fn render(&mut self, fb: &mut Framebuffer);
}
```

**Window chrome (Win3.1 style):**
- Title bar: 20px, blue (#000080), white text
- Buttons: Minimize, Maximize, Close (3D beveled)
- Borders: 4px gray, beveled (light top-left, dark bottom-right)

### Phase 7: Widgets

Build UI widgets.

**Files:**
- `kernel/src/gui/widgets/mod.rs`
- `kernel/src/gui/widgets/button.rs`
- `kernel/src/gui/widgets/textbox.rs`
- `kernel/src/gui/widgets/menu.rs`
- `kernel/src/gui/widgets/scrollbar.rs`

**Requirements:**
- Button: 3D beveled, press state, click callback
- TextBox: Editable text, cursor, selection
- Menu: Dropdown menus with items
- Scrollbar: Vertical/horizontal scrolling

### Phase 8: RAM Filesystem

Simple in-memory filesystem.

**Files:**
- `kernel/src/fs/mod.rs`
- `kernel/src/fs/ramfs.rs`

**Requirements:**
```rust
pub struct RamFs {
    root: Directory,
}

impl RamFs {
    pub fn create_file(&mut self, path: &str, content: &[u8]);
    pub fn read_file(&self, path: &str) -> Option<&[u8]>;
    pub fn list_dir(&self, path: &str) -> Vec<&str>;
}
```

Pre-populate with:
- `/Documents/readme.txt` - "Welcome to rust-OS!"
- `/Documents/hello.txt` - "Hello, World!"

### Phase 9: Applications

Implement the apps.

**Files:**
- `kernel/src/gui/apps/mod.rs`
- `kernel/src/gui/apps/program_manager.rs` - Desktop shell
- `kernel/src/gui/apps/notepad.rs` - Text editor
- `kernel/src/gui/apps/file_browser.rs` - File manager
- `kernel/src/gui/apps/settings.rs` - Settings panel
- `kernel/src/gui/apps/minesweeper.rs` - Game

**App trait:**
```rust
pub trait App {
    fn handle_event(&mut self, event: AppEvent) -> AppResponse;
    fn render(&self, canvas: &mut Canvas);
}
```

**Program Manager:**
- Teal background (#008080)
- 4 icons: Notepad, File Browser, Settings, Minesweeper
- Double-click icon to launch app

**Notepad:**
- Menu bar: File (New, Open, Save), Edit (Cut, Copy, Paste)
- Scrollable text area
- Load/save from RAM filesystem

**File Browser:**
- Tree view (left) + file list (right)
- Navigate folders, open .txt in Notepad

**Settings:**
- Desktop color picker
- Mouse speed slider
- About tab

**Minesweeper:**
- 9x9 grid, 10 mines
- Left-click reveal, right-click flag
- Win/lose dialogs

### Phase 10: Polish & Verification

Final integration and testing.

**Tasks:**
1. Ensure all apps launch without panic
2. Test window dragging, resizing, closing
3. Test keyboard input in Notepad
4. Test mouse interactions
5. Run full verification suite

---

## Quick Reference

**Build:**
```bash
cd kernel && cargo bootimage
```

**Run manually:**
```bash
./tools/qemu-runner.sh
```

**Test:**
```bash
./tools/verify.py --quick   # Fast check
./tools/verify.py --all     # Full verification
```

**Serial output location:** Check for "GUI initialized" marker.

---

## Troubleshooting

**Build fails:**
- Check rust-toolchain.toml has nightly + rust-src
- Run `rustup component add rust-src llvm-tools-preview`

**QEMU crashes:**
- Check serial output for panic message
- Add more serial_println! debug statements

**No display:**
- Verify framebuffer initialization
- Check boot_info.framebuffer is Some

**Keyboard not working:**
- Check IRQ1 handler is registered
- Verify PIC is initialized and IRQ1 unmasked

---

## Current Status

Check these to see what's done:
1. `ls kernel/src/` - See implemented modules
2. `cargo build` in kernel/ - Check if it compiles
3. `./tools/verify.py --quick` - Run verification

## Next Steps

If this is your first iteration, start with Phase 1: Bootable Kernel.
If kernel boots, check `./tools/verify.py --quick` output to see what's failing.
Work through phases sequentially until all verification passes.

**Remember:** Output `<promise>RALPH_LOOP_COMPLETE</promise>` ONLY when `./tools/verify.py --all` passes!
