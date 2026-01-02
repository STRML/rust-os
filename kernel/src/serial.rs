//! Serial port driver for debug output.
//!
//! Outputs to COM1 (0x3F8) which QEMU captures with -serial stdio.

use spin::Mutex;
use x86_64::instructions::port::Port;
use core::fmt;
use lazy_static::lazy_static;

/// COM1 port address
const COM1: u16 = 0x3F8;

lazy_static! {
    /// Global serial port writer
    pub static ref SERIAL1: Mutex<SerialPort> = Mutex::new(SerialPort::new(COM1));
}

/// Initialize the serial port. Call this before using serial_println!
pub fn init() {
    SERIAL1.lock().init();
}

/// Serial port wrapper
pub struct SerialPort {
    data: Port<u8>,
    int_enable: Port<u8>,
    fifo_ctrl: Port<u8>,
    line_ctrl: Port<u8>,
    modem_ctrl: Port<u8>,
    line_status: Port<u8>,
}

impl SerialPort {
    /// Create a new serial port at the given base address.
    pub const fn new(base: u16) -> Self {
        unsafe {
            Self {
                data: Port::new(base),
                int_enable: Port::new(base + 1),
                fifo_ctrl: Port::new(base + 2),
                line_ctrl: Port::new(base + 3),
                modem_ctrl: Port::new(base + 4),
                line_status: Port::new(base + 5),
            }
        }
    }

    /// Initialize the serial port.
    pub fn init(&mut self) {
        unsafe {
            // Disable interrupts
            self.int_enable.write(0x00);

            // Enable DLAB (set baud rate divisor)
            self.line_ctrl.write(0x80);

            // Set divisor to 3 (lo byte) 38400 baud
            self.data.write(0x03);
            self.int_enable.write(0x00); // (hi byte)

            // 8 bits, no parity, one stop bit
            self.line_ctrl.write(0x03);

            // Enable FIFO, clear them, with 14-byte threshold
            self.fifo_ctrl.write(0xC7);

            // IRQs enabled, RTS/DSR set
            self.modem_ctrl.write(0x0B);

            // Set in loopback mode, test the serial chip
            self.modem_ctrl.write(0x1E);

            // Test serial chip (send byte 0xAE and check if we receive it)
            self.data.write(0xAE);

            // Check if serial is faulty
            if self.data.read() != 0xAE {
                return; // Serial is faulty, but we'll try anyway
            }

            // Set in normal operation mode
            self.modem_ctrl.write(0x0F);
        }
    }

    /// Wait until transmit buffer is empty.
    fn wait_for_transmit(&mut self) {
        unsafe {
            while self.line_status.read() & 0x20 == 0 {
                core::hint::spin_loop();
            }
        }
    }

    /// Write a byte to the serial port.
    pub fn write_byte(&mut self, byte: u8) {
        self.wait_for_transmit();
        unsafe {
            self.data.write(byte);
        }
    }
}

impl fmt::Write for SerialPort {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
        Ok(())
    }
}

/// Print to serial port.
#[macro_export]
macro_rules! serial_print {
    ($($arg:tt)*) => {{
        use core::fmt::Write;
        let _ = write!($crate::serial::SERIAL1.lock(), $($arg)*);
    }};
}

/// Print to serial port with newline.
#[macro_export]
macro_rules! serial_println {
    () => ($crate::serial_print!("\n"));
    ($($arg:tt)*) => ($crate::serial_print!("{}\n", format_args!($($arg)*)));
}
