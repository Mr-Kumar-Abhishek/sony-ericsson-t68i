#![cfg_attr(not(test), no_std)]

pub mod aarch64;
pub mod armv4t;
pub mod intrinsics;
pub mod mmio;

#[inline(always)]
pub fn wait_for_interrupt() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    aarch64::wait_for_interrupt();
    #[cfg(all(target_arch = "arm", not(test)))]
    armv4t::wait_for_interrupt();
    #[cfg(test)]
    core::hint::spin_loop();
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    aarch64::disable_irqs();
    #[cfg(all(target_arch = "arm", not(test)))]
    armv4t::disable_irqs();
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "aarch64", not(test)))]
    aarch64::enable_irqs();
    #[cfg(all(target_arch = "arm", not(test)))]
    armv4t::enable_irqs();
}
