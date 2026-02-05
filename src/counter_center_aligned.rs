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
    defmt::println!("STM32F103C8 Timer as Counter Center Aligned");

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
        (*pac::TIM2::ptr())
            .cr1()
            .modify(|_, w| w.cms().center_aligned1());
    }

    counter.start(3000.millis()).unwrap();

    let mut last_update_time = counter.now();

    let interval = 500.millis::<1, 1000>();

    loop {
        let now = counter.now();

        let delta = last_update_time.ticks().abs_diff(now.ticks());

        if delta >= interval.ticks() {
            match now.ticks() > last_update_time.ticks() {
                true => defmt::println!("Upcounting"),
                false => defmt::println!("Downcounting"),
            }
            defmt::println!(
                "{} ms passed | Current counter value: {}",
                interval.to_millis(),
                now.ticks()
            );
            last_update_time = now;
        }
    }
}
