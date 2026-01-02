//! Heap allocator for rust-OS.
//!
//! Uses linked_list_allocator for dynamic memory allocation.
//! With Limine, we can use the HHDM to access physical memory directly.

use linked_list_allocator::LockedHeap;
use core::alloc::Layout;

/// Heap size: 16 MB
pub const HEAP_SIZE: usize = 16 * 1024 * 1024;

/// Global allocator instance
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

/// Initialize the heap allocator using a memory region from Limine.
///
/// # Safety
/// The caller must ensure:
/// - `heap_start` is a valid virtual address in the HHDM
/// - The memory region is not used for anything else
/// - This function is only called once
pub unsafe fn init_heap(heap_start: usize, size: usize) {
    ALLOCATOR.lock().init(heap_start as *mut u8, size);
}

/// Find a suitable memory region for the heap from the Limine memory map.
/// Returns the virtual address (in HHDM) of the heap start.
pub fn find_heap_region(
    memory_map: &limine::response::MemoryMapResponse,
    hhdm_offset: u64,
    required_size: usize,
) -> Option<usize> {
    use limine::memory_map::EntryType;

    for entry in memory_map.entries() {
        if entry.entry_type == EntryType::USABLE && entry.length >= required_size as u64 {
            // Use this region - convert physical to virtual via HHDM
            let phys_addr = entry.base;
            let virt_addr = hhdm_offset + phys_addr;
            return Some(virt_addr as usize);
        }
    }
    None
}
