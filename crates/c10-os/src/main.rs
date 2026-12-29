#![no_std]
#![no_main]

use core::panic::PanicInfo;

use c10_arch::Arch;
use c10_drivers::buzzer::MonoBuzzer;
use c10_drivers::flash::NorFlashMmio;
use c10_drivers::gsm900::GsmBand;
use c10_drivers::keypad::KeypadMatrix;
use c10_drivers::lcd::AlphaLcdController;
use c10_drivers::pmu::PmuDriver;
use c10_drivers::serial::ServiceUart;
use c10_os::C10System;

static mut SYS: C10System = C10System::new();

#[no_mangle]
pub extern "C" fn kernel_main() -> ! {
    let lcd = AlphaLcdController::new();
    let mut keypad = KeypadMatrix::new();
    let flash = NorFlashMmio::new();
    let uart = ServiceUart::new();
    let pmu = PmuDriver::new();

    let sys = unsafe { &mut *core::ptr::addr_of_mut!(SYS) };

    unsafe {
        lcd.init();
        keypad.init();
        sys.os.modem.init(GsmBand::Gsm900);
        let _ = sys.os.modem.read_sim_hardware();
    }

    let _ = sys.os.fs.load_from_flash(&flash);
    sys.boot();

    unsafe {
        lcd.flush(&sys.os.lcd);
    }

    loop {
        if let Some(ke) = unsafe { keypad.poll() } {
            let _ = sys.send_key_from_server(sys.ui_caps, ke);
        }

        if let Some(byte) = unsafe { uart.read_byte() } {
            if let Some(resp) = sys.os.at.feed_byte(byte, &sys.os.modem, &sys.os.battery) {
                unsafe { uart.write_bytes(resp.as_bytes()) };
            }
        }

        unsafe {
            sys.os.battery.charging = pmu.is_charging();
        }

        sys.tick(10);

        unsafe {
            lcd.set_backlight(sys.os.timer.backlight_on);
            lcd.flush(&sys.os.lcd);
            MonoBuzzer::flush_to_hardware(&sys.os.buzzer);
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
