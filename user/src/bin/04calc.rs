#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    let mut sum: u64 = 0;
    for i in 1..=100u64 {
        sum += i;
    }
    let mut fact: u64 = 1;
    for i in 1..=20u64 {
        fact *= i;
    }
    println!("1+2+...+100 = {}", sum);
    println!("20! = {}", fact);
    println!("Test calc OK!");
    0
}
