
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
struct ColorCode(u8);

impl ColorCode {
    pub fn new(foreground: Color, background: Color) -> ColorCode {
        ColorCode((foreground as u8) << 4 | (background as u8))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(C)]
struct ScreenChar {
    ascii_character: u8, 
    color_code: ColorCode, 
}

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;

#[repr(transparent)]
struct Buffer {
    chars: [[ScreenChar; BUFFER_WIDTH]; BUFFER_HEIGHT], 
}

struct Write {
    cursor_position: usize, 
    color_code: ColorCode, 
    buffer: &'static mut Buffer, 
}
impl Writer {
    /// TODO 1: Write a single byte to the screen.
    ///
    /// Logic:
    /// - Check if the `byte` is a newline character ('\n'). If so, call `self.new_line()`.
    /// - If it's a normal character:
    ///   - Check if `cursor_position` has reached the end of the line (>= BUFFER_WIDTH).
    ///     If so, call `self.new_line()`.
    ///   - Calculate the row (always writing to the bottom row: `BUFFER_HEIGHT - 1`).
    ///   - Calculate the col (`self.cursor_position`).
    ///   - Write a `ScreenChar` { ascii_character: byte, color_code: self.color_code }
    ///     to `self.buffer.chars[row][col]`.
    ///   - Move the cursor to the right (`self.cursor_position += 1`).
    pub fn write_byte(&mut self, byte: u8) {
        // [Implement logic here]
    }

    /// TODO 4: Write an entire string to the screen.
    ///
    /// Logic:
    /// - Iterate over all bytes in the string `s`.
    /// - For each byte, call `self.write_byte(byte)`.
    /// - (Optional) Handle non-printable characters (e.g., characters not in ASCII range 0x20..=0x7e).
    ///   You can replace them with a specific block character (like 0xfe).
    pub fn write_string(&mut self, s: &str) {
        // [Implement logic here]
    }

    /// TODO 3: Handle newline and scrolling.
    ///
    /// Logic:
    /// - We always write on the bottom row. So a "newline" means moving all text UP by one row.
    /// - Iterate through all rows from 1 to `BUFFER_HEIGHT - 1`.
    /// - For each row, copy its contents to the row above it (row - 1).
    /// - Clear the very bottom row by calling `self.clear_row(BUFFER_HEIGHT - 1)`.
    /// - Reset `self.cursor_position` to 0.
    fn new_line(&mut self) {
        // [Implement logic here]
    }

    /// TODO 2: Clear a specific row by filling it with blank spaces.
    ///
    /// Logic:
    /// - Create a blank `ScreenChar` with a space character (' ') and the current `color_code`.
    /// - Iterate from column 0 to `BUFFER_WIDTH - 1`.
    /// - Write the blank character into `self.buffer.chars[row][col]`.
    fn clear_row(&mut self, row: usize) {
        // [Implement logic here]
    }
}

/// TODO 5 (Advanced): Implement the `core::fmt::Write` trait.
/// 
/// This is required to use Rust's powerful formatting macros like `write!` and `writeln!`.
/// 
/// Note: You need to import `core::fmt` first.
/*
impl core::fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        self.write_string(s);
        Ok(())
    }
}
*/