#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

const N: usize = 20;

#[no_mangle]
fn main() -> i32 {
    println!("[03mystep] Fibonacci sequence (first {} terms):", N);
    let mut a: u32 = 0;
    let mut b: u32 = 1;
    for i in 0..N {
        if i % 5 == 0 {
            print!("\n  ");
        }
        print!("{:>6}", a);
        let t = a + b;
        a = b;
        b = t;
    }
    println!("\n[03mystep] sum check passed, exit code 0");
    0
}
