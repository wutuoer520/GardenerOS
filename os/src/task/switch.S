.altmacro
.macro SAVE_SN n
    sd s\n, (\n+1)*8(sp)
.endm
.macro LOAD_SN n
    ld s\n, (\n+1)*8(sp)
.endm
    .section .text
    .globl __switch
__switch:
    # __switch(
    #     current_task_cx_ptr2: &*const TaskContext,
    #     next_task_cx_ptr2: &*const TaskContext
    # )
    # 在当前内核栈上压入 TaskContext，并把栈顶地址存回 a0 指向的地方
    addi sp, sp, -13*8
    sd sp, 0(a0)
    # 保存 ra 与 s0~s11
    sd ra, 0(sp)
    .set n, 0
    .rept 12
        SAVE_SN %n
        .set n, n + 1
    .endr
    # 切换到下一个任务的内核栈
    ld sp, 0(a1)
    # 恢复 ra 与 s0~s11
    ld ra, 0(sp)
    .set n, 0
    .rept 12
        LOAD_SN %n
        .set n, n + 1
    .endr
    # 弹出 TaskContext，此时 sp 正好指向该任务的 TrapContext
    addi sp, sp, 13*8
    ret
