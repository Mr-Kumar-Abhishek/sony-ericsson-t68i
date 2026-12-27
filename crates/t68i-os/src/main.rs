#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]

#[cfg(not(test))]
use core::panic::PanicInfo;

#[cfg(not(test))]
#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let mut sys = t68i_os::servers::T68iSystem::new();
    sys.boot();
    loop {
        sys.tick(1);
        t68i_arch::wait_for_interrupt();
    }
}

#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    t68i_arch::disable_irqs();
    loop {
        t68i_arch::wait_for_interrupt();
    }
}
