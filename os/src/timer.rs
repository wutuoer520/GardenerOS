//! 时钟与定时器：读取 mtime、设置下一次时钟中断、换算毫秒
use crate::config::CLOCK_FREQ;
use crate::sbi::set_timer;
use riscv::register::time;

const TICKS_PER_SEC: usize = 200;
const MSEC_PER_SEC: usize = 1000;

/// 读取当前 mtime（自加电以来的时钟周期数）
pub fn get_time() -> usize {
    time::read()
}

/// 把下一次时钟中断安排在 1/TICKS_PER_SEC 秒之后（200Hz，即 5ms）
pub fn set_next_trigger() {
    set_timer(get_time() + CLOCK_FREQ / TICKS_PER_SEC);
}

/// 以毫秒为单位返回当前时间，供应用里的 sleep 使用
pub fn get_time_ms() -> usize {
    time::read() / (CLOCK_FREQ / MSEC_PER_SEC)
}
