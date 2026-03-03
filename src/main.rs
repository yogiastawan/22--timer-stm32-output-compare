#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m_rt::entry;
use stm32f1xx_hal::{
    flash::FlashExt,
    pac::{self},
    prelude::*,
    rcc::{Config, RccExt},
    time::Hertz,
    timer::Timer,
};

#[entry]
fn main() -> ! {
    defmt::println!("STM32F103C8 Timer Ouput Compare");

    let dp = pac::Peripherals::take().unwrap();

    let mut flash = dp.FLASH.constrain();

    let rcc = dp.RCC.constrain();

    let clock_config = Config::default()
        .use_hse(Hertz::MHz(8))
        .sysclk(Hertz::MHz(72))
        .hclk(Hertz::MHz(72))
        .pclk1(Hertz::MHz(36));

    let mut clocks = rcc.freeze(clock_config, &mut flash.acr);

    // dp.DBGMCU.cr().modify(|_, w| {
    //     w.dbg_sleep().set_bit();
    //     w.dbg_stop().set_bit();
    //     w.dbg_standby().set_bit()
    // });

    let mut gpioa = dp.GPIOA.split(&mut clocks);

    let _channel_1 = gpioa.pa0.into_alternate_push_pull(&mut gpioa.crl);
    let _channel_2 = gpioa.pa1.into_alternate_push_pull(&mut gpioa.crl);

    let timer2 = Timer::new(dp.TIM2, &mut clocks);

    let mut counter = timer2.counter_hz();

    let timer2_register = unsafe { &*pac::TIM2::ptr() };

    // OC1M = 0b011 (Toggle mode for Channel)
    timer2_register
        .ccmr1_output()
        .modify(|_, w| unsafe { w.oc1m().bits(0b011) });
    timer2_register
        .ccmr1_output()
        .modify(|_, w| unsafe { w.oc2m().bits(0b011) });

    // enable capture/compare
    timer2_register.ccer().modify(|_, w| w.cc1e().set_bit());
    timer2_register.ccer().modify(|_, w| w.cc2e().set_bit());

    // set polarity output
    // PA0 will be HIGH at first toggle
    timer2_register.ccer().modify(|_, w| w.cc1p().clear_bit());
    // PA1 will be LOW saat first toggle
    timer2_register.ccer().modify(|_, w| w.cc2p().set_bit());

    // mengeset ccr ke 0
    timer2_register.ccr1().write(|w| unsafe { w.bits(0) });
    timer2_register.ccr2().write(|w| unsafe { w.bits(0) });

    // Reset counter register start from 0 (optional)
    timer2_register.cnt().write(|w| unsafe { w.cnt().bits(0) });

    // counter.start(Hertz::millis(2000)).unwrap(); // periodi 2 seconds= 0.5 Hz
    counter.start_raw(7199, 20000); // or use this


    loop {
        cortex_m::asm::nop();
        // cortex_m::asm::wfi();
    }
}
