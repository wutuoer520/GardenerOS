#![no_std]
#![no_main]

#[macro_use]
mod console;
#[cfg(feature = "demo")]
mod demo;
mod lang_items;
mod sbi;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));

pub fn clear_bss() {
    extern "C" {
        fn sbss();
        fn ebss();
    }
    let sbss_ptr = sbss as *const () as usize;
    let ebss_ptr = ebss as *const () as usize;
    (sbss_ptr..ebss_ptr).for_each(|a| unsafe { (a as *mut u8).write_volatile(0) });
}

#[no_mangle]
pub fn rust_main() -> ! {
    #[cfg(feature = "demo")]
    {
        demo::banner();
        demo::print_layout();
        println!("");
        demo::dirty_bss();
    }

    clear_bss();

    #[cfg(feature = "demo")]
    {
        demo::check_bss();
        println!("");
        demo::run();
    }

    #[cfg(not(feature = "demo"))]
    {
        extern "C" {
            fn stext();
            fn etext();
            fn srodata();
            fn erodata();
            fn sdata();
            fn edata();
            fn sbss();
            fn ebss();
            fn boot_stack();
            fn boot_stack_top();
        }
        println!("Hello, world!");
        println!(
            ".text [{:#x}, {:#x})",
            stext as *const () as usize,
            etext as *const () as usize
        );
        println!(
            ".rodata [{:#x}, {:#x})",
            srodata as *const () as usize,
            erodata as *const () as usize
        );
        println!(
            ".data [{:#x}, {:#x})",
            sdata as *const () as usize,
            edata as *const () as usize
        );
        println!(
            "boot_stack [{:#x}, {:#x})",
            boot_stack as *const () as usize,
            boot_stack_top as *const () as usize
        );
        println!(
            ".bss [{:#x}, {:#x})",
            sbss as *const () as usize,
            ebss as *const () as usize
        );
        println!("Hello, world!");
        panic!("Shutdown machine!");
    }
}
