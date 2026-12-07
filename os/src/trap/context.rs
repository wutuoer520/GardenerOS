use riscv::register::sstatus::{self, SPP, Sstatus};

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: Sstatus,
    pub sepc: usize,
}

impl TrapContext {
    pub fn set_sp(&mut self, sp: usize) {
        self.x[2] = sp;
    }
    pub fn app_init_context(entry: usize, sp: usize) -> Self {
        // riscv 0.10 的 set_spp 是模块级函数，直接改写 sstatus 寄存器
        unsafe {
            sstatus::set_spp(SPP::User);
            // 置 SPIE，sret 之后 SIE=1，用户态才能收到时钟中断
            sstatus::set_spie();
        }
        let mut cx = Self {
            x: [0; 32],
            sstatus: sstatus::read(),
            sepc: entry,
        };
        cx.set_sp(sp);
        cx
    }
}
