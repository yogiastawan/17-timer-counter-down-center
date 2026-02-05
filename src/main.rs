#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::{
    flash::FlashExt,
    pac,
    prelude::*,
    rcc::{Config, RccExt},
    time::Hertz,
};

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Timer as Counter Downcounting");

    let dp = pac::Peripherals::take().unwrap();

    let mut flash = dp.FLASH.constrain();

    let rcc = dp.RCC.constrain();

    let clock_config = Config::default()
        .use_hse(Hertz::MHz(8))
        .sysclk(Hertz::MHz(72))
        .hclk(Hertz::MHz(36))
        .pclk1(Hertz::MHz(36));

    let mut clocks = rcc.freeze(clock_config, &mut flash.acr);

    let mut counter = dp.TIM2.counter::<1_000>(&mut clocks);

    unsafe {
        (*pac::TIM2::ptr()).cr1().modify(|_, w| w.dir().down());
    }
    // _embedded_hal_timer_CountDown::start(&mut counter, 3000.millis());
    counter.start(3000.millis()).unwrap();

    let mut last_update_time = counter.now();

    let interval = 1000.millis::<1, 1000>();

    loop {
        let now = counter.now();

        if last_update_time.ticks().wrapping_sub(now.ticks()) >= interval.ticks() {
            defmt::println!("1000 ms passed | Current counter value: {}", now.ticks());
            last_update_time = now;
        }
    }
}
