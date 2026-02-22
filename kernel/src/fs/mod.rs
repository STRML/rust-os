//\! Filesystem for rust-OS.

pub mod ramfs;

pub use ramfs::RamFs;

use spin::Mutex;
use lazy_static::lazy_static;

lazy_static\! {
    /// Global filesystem instance
    pub static ref FS: Mutex<RamFs> = Mutex::new(RamFs::new());
}

/// Initialize the filesystem with default files
pub fn init() {
    let mut fs = FS.lock();
    // Documents
    fs.create_file("/Documents/readme.txt",
        b"Welcome to rust-OS\!\n\nThis is a demonstration operating system\nwritten entirely in Rust.\n\nFeatures:\n- Windows 3.1-style GUI\n- PS/2 keyboard and mouse\n- In-memory filesystem\n- Notepad, Minesweeper, and more\!");
    fs.create_file("/Documents/hello.txt",
        b"Hello, World\!\n\nThis is a sample text file.\nYou can open it in Notepad.");
    fs.create_file("/Documents/notes.txt",
        b"Meeting Notes - 2026\n====================\n\nAgenda:\n1. Review kernel boot sequence\n2. Discuss GUI widget system\n3. Plan filesystem expansion\n\nAction items:\n- Add scrollbar to file browser\n- Implement file save in Notepad\n- Add more desktop icons");
    // System
    fs.create_file("/System/version.txt",
        b"rust-OS v0.1.0\n\nArchitecture: x86_64\nBootloader: Limine (UEFI)\nKernel: no_std Rust (nightly)\nTimer: 100 Hz (PIC 8259)\nDisplay: Double-buffered BGRA\nHeap: 16 MB (linked_list_allocator)");
    fs.create_file("/System/drivers.txt",
        b"Loaded Drivers\n==============\n\n[OK] Serial (COM1, 38400 baud)\n[OK] PIT (100 Hz)\n[OK] PS/2 Keyboard (US layout)\n[OK] PS/2 Mouse (3-button)\n[OK] Framebuffer (BGRA)\n[OK] RamFS");
    // Utilities
    fs.create_file("/Utilities/help.txt",
        b"rust-OS Help\n============\n\nKeyboard Shortcuts:\n  Arrow keys: navigate file list\n  Enter: open selected item\n  Backspace: go up one directory\n\nMouse:\n  Single-click: select item\n  Double-click: open file or folder\n\nNotepad:\n  Type to edit, Backspace to delete");
    crate::serial_println\!("Filesystem initialized with sample files");
}
