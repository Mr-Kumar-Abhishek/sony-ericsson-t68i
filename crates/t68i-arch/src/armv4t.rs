/// Ericsson ARM7TDMI (ARMv4T) baseband platform metadata for Sony Ericsson T68i.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EricssonBootInfo {
    pub cpu_name: &'static str,
    pub clock_hz: u32,
    pub flash_base: usize,
    pub flash_bytes: usize,
    pub sram_base: usize,
    pub sram_bytes: usize,
}

pub const ERICSSON_T68I_INFO: EricssonBootInfo = EricssonBootInfo {
    cpu_name: "Ericsson ARM7TDMI Baseband + AVR MCU",
    clock_hz: 26_000_000,
    flash_base: 0x1000_0000,
    flash_bytes: 1_048_576,
    sram_base: 0x03FE_0000,
    sram_bytes: 131_072,
};

#[cfg(all(target_arch = "arm", not(test)))]
core::arch::global_asm!(
    r#"
.section .vectors, "ax"
.global _start
_start:
    b _ericsson_reset
    b _ericsson_undef
    b _ericsson_swi
    b _ericsson_pabort
    b _ericsson_dabort
    nop
    b _ericsson_irq
    b _ericsson_fiq

.section .text.boot, "ax"
_ericsson_reset:
    mrs r0, cpsr
    orr r0, r0, #0xC0
    msr cpsr_c, r0
    ldr sp, =__stack_top
    bl  kernel_main
1:
    b   1b

_ericsson_undef:
_ericsson_swi:
_ericsson_pabort:
_ericsson_dabort:
_ericsson_irq:
_ericsson_fiq:
    b .
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    core::hint::spin_loop();
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "orr {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "bic {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}
