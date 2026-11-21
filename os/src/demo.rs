//! Demo mode, compiled only with `cargo build --release --features demo`.
//! It shows the memory layout, clears bss, and offers a tiny interactive
//! menu to demonstrate SBI input, panic handling and shutdown.

use crate::sbi::{console_getchar, shutdown};

/// A static array placed in .bss, used to observe what clear_bss does.
static mut BSS_TEST: [u8; 8] = [0; 8];

fn bss_ptr() -> *mut u8 {
    core::ptr::addr_of_mut!(BSS_TEST) as *mut u8
}

fn fill_bss(value: u8) {
    for i in 0..8 {
        unsafe {
            core::ptr::write_volatile(bss_ptr().add(i), value);
        }
    }
}

fn read_bss() -> [u8; 8] {
    let mut buf = [0u8; 8];
    for i in 0..8 {
        buf[i] = unsafe { core::ptr::read_volatile(bss_ptr().add(i)) };
    }
    buf
}

fn print_bytes(tag: &str, data: [u8; 8]) {
    print!("    {} ", tag);
    for b in data.iter() {
        print!("{:02X} ", b);
    }
    println!("");
}

pub fn banner() {
    println!("");
    println!("==================================================");
    println!("  GardenerOS - Lab 2: a minimal bare-metal kernel");
    println!("  24301088 Feng Zhangting");
    println!("==================================================");
    println!("  OpenSBI has jumped to our kernel at 0x80200000.");
    println!("  Everything below is printed by our own kernel.");
    println!("");
}

struct Section {
    name: &'static str,
    start: usize,
    end: usize,
}

fn sections() -> [Section; 5] {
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
    [
        Section {
            name: ".text",
            start: stext as *const () as usize,
            end: etext as *const () as usize,
        },
        Section {
            name: ".rodata",
            start: srodata as *const () as usize,
            end: erodata as *const () as usize,
        },
        Section {
            name: ".data",
            start: sdata as *const () as usize,
            end: edata as *const () as usize,
        },
        Section {
            name: "boot_stack",
            start: boot_stack as *const () as usize,
            end: boot_stack_top as *const () as usize,
        },
        Section {
            name: ".bss",
            start: sbss as *const () as usize,
            end: ebss as *const () as usize,
        },
    ]
}

pub fn print_layout() {
    println!("[1] Memory layout, decided by src/linker.ld:");
    println!("    {:<12}{:<13}{:<13}{:>7}", "segment", "start", "end", "size");
    let mut total = 0usize;
    for s in sections().iter() {
        let size = s.end - s.start;
        total += size;
        println!(
            "    {:<12}{:#010x}   {:#010x}   {:>4} KiB",
            s.name,
            s.start,
            s.end,
            size / 1024
        );
    }
    println!("    {:<12}{:<26}{:>4} KiB", "total", "", total / 1024);
}

/// Called before clear_bss: dirty the bss segment on purpose.
pub fn dirty_bss() {
    println!("[2] BSS check: a static array BSS_TEST lives in .bss");
    fill_bss(0xAA);
    print_bytes("dirty before clear_bss:", read_bss());
}

/// Called after clear_bss: the dirty bytes must be gone.
pub fn check_bss() {
    let data = read_bss();
    print_bytes("after  clear_bss     :", data);
    if data.iter().all(|&b| b == 0) {
        println!("    => all zeros, uninitialized globals really start from 0");
    } else {
        println!("    => not cleared!");
    }
}

fn help() {
    println!("[3] Press a key to test SBI read / panic / shutdown:");
    println!("    i  print the memory layout again");
    println!("    b  run the bss demo again");
    println!("    p  trigger a panic (panic handler + shutdown)");
    println!("    q  shutdown through SBI and quit qemu");
    println!("    h  show this help");
    print!("> ");
}

pub fn run() -> ! {
    help();
    loop {
        let c = console_getchar();
        if c == usize::MAX {
            continue;
        }
        match c as u8 {
            b'i' | b'I' => {
                print_layout();
                print!("> ");
            }
            b'b' | b'B' => {
                fill_bss(0xAA);
                print_bytes("dirty before clear_bss:", read_bss());
                crate::clear_bss();
                check_bss();
                print!("> ");
            }
            b'p' | b'P' => {
                println!("");
                panic!("this is a demo panic!");
            }
            b'q' | b'Q' => {
                println!("");
                println!("kernel asks OpenSBI to shutdown ...");
                shutdown();
            }
            b'h' | b'H' => help(),
            _ => continue,
        }
    }
}
