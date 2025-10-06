#![no_std]

use core::fmt;

const VGA_BUFFER: *mut u8 = 0xb8000 as *mut u8;

pub struct Writer {
    column_position: usize,
}

impl Writer {
    pub fn new() -> Writer {
        Writer { column_position: 0 }
    }

    pub fn write_byte(&mut self, byte: u8) {
        unsafe {
            let index = self.column_position * 2;
            *VGA_BUFFER.add(index) = byte;
            *VGA_BUFFER.add(index + 1) = 0x07; // light grey on black
            self.column_position += 1;
        }
    }

    pub fn write_str(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_str(s);
        Ok(())
    }
}

#[macro_export]
macro_rules! vga_println {
    ($($arg:tt)*) => ({
        use core::fmt::Write;
        let mut w = $crate::Writer::new();
        let _ = write!(w, $($arg)*);
    });
}
