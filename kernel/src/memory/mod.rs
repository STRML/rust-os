//! Memory management for rust-OS.
//!
//! Handles heap allocation using Limine's HHDM.

pub mod heap;

pub use heap::{find_heap_region, init_heap, HEAP_SIZE};
