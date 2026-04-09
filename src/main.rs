#![no_std]      // 不链接 Rust 标准库
#![no_main]     // 禁用所有 Rust 层级的入口点

mod vga_buffer;
use core::panic::PanicInfo;
use vga_buffer::{ ScreenChar, Writer, Buffer, ColorCode, Color };

// 静态字符串
static HELLO: &[u8] = b"Hello World!";

// 内核入口点，链接器会默认寻找 `_start`
#[unsafe(no_mangle)] 
pub extern "C" fn _start() -> ! {
    // 将地址 0xb8000 转换为可变裸指针（VGA 文本缓冲区的起始地址）
    let vga_buffer = unsafe { &mut *(0xb8000 as *mut Buffer) }; 
    let mut writer = Writer {
        cursor_position: 0, 
        color_code: ColorCode::new(Color::Black, Color::White),
        buffer: vga_buffer,
    }; 
    let hello_str = str::from_utf8(HELLO).unwrap();
    writer.write_string(hello_str);

    loop {} // 让程序无限循环
}

// 发生 panic 时调用的函数
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

