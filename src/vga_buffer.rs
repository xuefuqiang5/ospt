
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
pub struct ColorCode(u8);

impl ColorCode {
    pub fn new(foreground: Color, background: Color) -> ColorCode {
        ColorCode((foreground as u8) << 4 | (background as u8))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(C)]
pub struct ScreenChar {
    ascii_character: u8, 
    color_code: ColorCode, 
}

const BUFFER_HEIGHT: usize = 25;
const BUFFER_WIDTH: usize = 80;

#[repr(transparent)]
pub struct Buffer {
    chars: [[ScreenChar; BUFFER_WIDTH]; BUFFER_HEIGHT], 
}

pub struct Writer {
    pub cursor_position: usize, 
    pub color_code: ColorCode, 
    pub buffer: &'static mut Buffer, 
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
        assert!(self.cursor_position < (BUFFER_HEIGHT * BUFFER_WIDTH)); 
        match byte {
            b'\n' => {
                self.cursor_position += BUFFER_WIDTH;
            } 
            b'\r' => {
                let current_col = self.cursor_position % BUFFER_WIDTH;
                self.cursor_position -= current_col;
            }
            _ => {
                let x = self.cursor_position / BUFFER_WIDTH;
                let y = self.cursor_position % BUFFER_WIDTH;
                let sc = ScreenChar { ascii_character: byte, color_code: self.color_code };
                self.buffer.chars[x][y] = sc;
                self.cursor_position += 1;
            }
        }
        while self.cursor_position >= BUFFER_HEIGHT * BUFFER_WIDTH {
            self.roll_screen();
        }

 }

   pub fn roll_screen(&mut self) {
        for i in 0..(BUFFER_HEIGHT - 1) * BUFFER_WIDTH {
            let x = i / BUFFER_WIDTH;
            let y = i % BUFFER_WIDTH;
            self.buffer.chars[x][y]  = self.buffer.chars[x+1][y];
        }
        for i in ((BUFFER_HEIGHT-1) * BUFFER_WIDTH)..BUFFER_HEIGHT * BUFFER_WIDTH {
            let x = i / BUFFER_WIDTH;
            let y = i % BUFFER_WIDTH;
            
            self.buffer.chars[x][y]  = ScreenChar { ascii_character: b' ', color_code: self.color_code };
        }
        if self.cursor_position < BUFFER_WIDTH { self.cursor_position = 0; return }
        self.cursor_position -= BUFFER_WIDTH;
        

    }

    pub fn write_string(&mut self, s: &str) {
        for c in s.bytes() {
            self.write_byte(c);
        }
    }
}
