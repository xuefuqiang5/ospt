#![no_std]      // 不链接 Rust 标准库
#![no_main]     // 禁用所有 Rust 层级的入口点

mod vga_buffer;
use core::panic::PanicInfo;

// 静态字符串
static HELLO: &[u8] = b"Hello World!";

// 内核入口点，链接器会默认寻找 `_start`
#[unsafe(no_mangle)] 
pub extern "C" fn _start() -> ! {
    // 将地址 0xb8000 转换为可变裸指针（VGA 文本缓冲区的起始地址）
    let vga_buffer = 0xb8000 as *mut u8;

    for (i, &byte) in HELLO.iter().enumerate() {
        unsafe {
            // 写入 ASCII 字符
            *vga_buffer.offset(i as isize * 2) = byte;
            // 写入颜色代码 (0xb 是亮青色 / light cyan)
            *vga_buffer.offset(i as isize * 2 + 1) = 0xb;
        }
    }

    loop {} // 让程序无限循环
}

// 发生 panic 时调用的函数
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

