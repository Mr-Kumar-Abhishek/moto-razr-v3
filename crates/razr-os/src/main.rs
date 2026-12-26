#![no_std]
#![no_main]

use core::panic::PanicInfo;

use razr_arch::Arch;
use razr_kernel::irq::IrqSource;
use razr_os::RazrMicrokernelOs;

static mut KERNEL_OS: RazrMicrokernelOs = RazrMicrokernelOs::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let os = unsafe { &mut *core::ptr::addr_of_mut!(KERNEL_OS) };
    os.boot();

    unsafe {
        os.display.flush_mmio();
    }

    loop {
        let _ = os.irqs.push(IrqSource::Timer1kHz);
        os.step_tick(10);
        unsafe {
            os.display.flush_mmio();
        }
        Arch::halt_wait_irq();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    Arch::disable_irqs();
    loop {
        Arch::halt_wait_irq();
    }
}
