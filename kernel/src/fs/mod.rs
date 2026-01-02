//! Filesystem for rust-OS.

pub mod ramfs;

pub use ramfs::RamFs;

use spin::Mutex;
use lazy_static::lazy_static;

lazy_static! {
    /// Global filesystem instance
    pub static ref FS: Mutex<RamFs> = Mutex::new(RamFs::new());
}

/// Initialize the filesystem with default files
pub fn init() {
    let mut fs = FS.lock();
    fs.create_file("/Documents/readme.txt", b"Welcome to rust-OS!");
    fs.create_file("/Documents/hello.txt", b"Hello, World!");
    crate::serial_println!("Filesystem initialized");
}
