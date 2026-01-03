//! Interrupt-safe synchronization primitives.

use spin::Mutex;
use x86_64::instructions::interrupts;

/// A mutex that disables interrupts while held.
/// This prevents deadlocks when interrupt handlers need to access shared data.
pub struct InterruptMutex<T> {
    inner: Mutex<T>,
}

impl<T> InterruptMutex<T> {
    /// Create a new InterruptMutex.
    pub const fn new(value: T) -> Self {
        Self {
            inner: Mutex::new(value),
        }
    }

    /// Lock the mutex, disabling interrupts.
    /// Returns a guard that re-enables interrupts when dropped.
    pub fn lock(&self) -> InterruptMutexGuard<'_, T> {
        let was_enabled = interrupts::are_enabled();
        interrupts::disable();

        InterruptMutexGuard {
            guard: Some(self.inner.lock()),
            was_enabled,
        }
    }
}

// Safety: Same as spin::Mutex
unsafe impl<T: Send> Send for InterruptMutex<T> {}
unsafe impl<T: Send> Sync for InterruptMutex<T> {}

/// Guard for InterruptMutex that re-enables interrupts on drop.
pub struct InterruptMutexGuard<'a, T> {
    // Option so we can drop it explicitly before re-enabling interrupts
    guard: Option<spin::MutexGuard<'a, T>>,
    was_enabled: bool,
}

impl<T> core::ops::Deref for InterruptMutexGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.guard.as_ref().unwrap()
    }
}

impl<T> core::ops::DerefMut for InterruptMutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        self.guard.as_mut().unwrap()
    }
}

impl<T> Drop for InterruptMutexGuard<'_, T> {
    fn drop(&mut self) {
        // CRITICAL: Release the inner lock FIRST, before re-enabling interrupts
        // This prevents a race where an interrupt could fire before the lock is released
        drop(self.guard.take());

        // Now re-enable interrupts if they were enabled before
        if self.was_enabled {
            interrupts::enable();
        }
    }
}
