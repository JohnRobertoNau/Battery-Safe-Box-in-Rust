// +---------------------------------------------------------------------------+
// |                             PM/MA lab skel                                |
// +---------------------------------------------------------------------------+

//! By default, this app prints a "Hello world" message with defmt.

#![no_std]
#![no_main]

use embassy_executor::Spawner;
// use embassy_net::StackResources;
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, panic_probe as _};
use embassy_rp::gpio::{Output, Level};


// Use the logging macros provided by defmt.
use defmt::*;

// Import interrupts definition module
mod irqs;

use embassy_rp::pwm::{Config as PwmConfig, Pwm, SetDutyCycle};
use fixed::traits::ToFixed;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Get a handle to the RP's peripherals.
    let peripherals = embassy_rp::init(Default::default());

    info!("Hello world!");

    // BUZZER START
    let mut buzzer = Output::new(peripherals.PIN_14, Level::Low); // GP14
    buzzer.set_high();
    Timer::after(Duration::from_millis(1000)).await;
    buzzer.set_low();
    // BUZZER END


    // SERVO START
    // Configure PWM for servo control
    let mut servo_config: PwmConfig = Default::default();

    // Set the calculated TOP value for 50 Hz PWM
    servo_config.top = 0xB71A; 

    // Set the clock divider to 64
    servo_config.divider = 64_i32.to_fixed(); // Clock divider = 64

    // Servo timing constants
    const PERIOD_US: usize = 20_000; // 20 ms period for 50 Hz
    const MIN_PULSE_US: usize = 500; // 0.5 ms pulse for 0 degrees
    const MAX_PULSE_US: usize = 2500; // 2.5 ms pulse for 180 degrees

    // Calculate the PWM compare values for minimum and maximum pulse widths
    let min_pulse = (MIN_PULSE_US * servo_config.top as usize) / PERIOD_US;
    let max_pulse = (MAX_PULSE_US * servo_config.top as usize) / PERIOD_US;

    let mut servo = Pwm::new_output_b(
        peripherals.PWM_SLICE7, 
        peripherals.PIN_15, 
        servo_config.clone()
    );
    
    // SERVO END

    let delay = Duration::from_secs(1);
    let mut direction = true;

    loop {
        Timer::after(delay).await;

        // if direction {
        //     info!("Servo la 180°");
        //     servo.set_duty_cycle(max_pulse as u16);
        // } else {
        //     info!("Servo la 0°");
        //     servo.set_duty_cycle(min_pulse as u16);
        // }

        direction = !direction;
    }
}