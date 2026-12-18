#![no_std]
#![no_main]
#![allow(static_mut_refs)]

mod arch;
mod drivers;
mod fs;
mod panic;
mod programs;
mod shell;
mod std;
mod tester;

use crate::{
    drivers::vga::{Color, Writer, writer},
    fs::FileSystem,
    std::alloc::Allocator,
};
use core::arch::global_asm;

const HEAP_START: usize = 0x0040_0000;
const HEAP_END: usize = 0x0080_0000;

pub static mut ALLOCATOR: Allocator = Allocator::new(HEAP_START, HEAP_END);
pub static mut WRITER: Writer = Writer::new(0, 0, Color::White, Color::Black);
pub static mut FS: FileSystem = FileSystem::new();

global_asm!(include_str!("arch/boot.asm"));

#[unsafe(no_mangle)]
pub fn kernel_main(mbi: *const u8) -> ! {
    writer().clear();

    tester::run();

    let info = unsafe { arch::mb::parse_mbi(mbi) };
    let info_exists = match info {
        Some(_) => true,
        None => false,
    };

    if info_exists {
        let mut fb = drivers::framebuffer::Framebuffer::new(info.unwrap());
        fb.write_str("hello\nworld", 0x00FF0000);
        fb.clear(0x00FF0000);
    } else {
        shell::run();
    }

    arch::cpu::halt();
}
