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

use core::cell::RefCell;

// Use the logging macros provided by defmt.
use defmt::*;

use embassy_rp::gpio::{Input, Pull};  // for KEYPAD

// Import interrupts definition module
mod irqs;

use embassy_rp::pwm::{Config as PwmConfig, Pwm, SetDutyCycle};
use fixed::traits::ToFixed;

// LCD START
// IMPORTURI
// use lcd1602_driver::{Builder, Display, DisplayMode};
// use embassy_rp::i2c::I2c;
// use embassy_rp::i2c::Config;
// use embassy_rp::peripherals::{I2C0, PIN_20, PIN_21};

// LCD END

// KEYPAD FUNCTION
#[embassy_executor::task]
async fn scan_keypad_task(
    mut row_pins: [Output<'static>; 4],
    col_pins: [Input<'static>; 4],
) {
    let keymap: [[char; 4]; 4] = [
        ['1', '2', '3', 'A'],
        ['4', '5', '6', 'B'],
        ['7', '8', '9', 'C'],
        ['*', '0', '#', 'D'],
    ];

    loop {
        for i in 0..4 {
            // Setează toate rândurile sus
            for r in row_pins.iter_mut() {
                r.set_high();
            }

            // Activează doar rândul curent
            row_pins[i].set_low();

            for (j, col) in col_pins.iter().enumerate() {
                if col.is_low() {
                    info!("Tasta apăsată: {}", keymap[i][j]);
                }
            }
        }

        Timer::after(Duration::from_millis(50)).await;
    }
}


#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Get a handle to the RP's peripherals.
    let peripherals = embassy_rp::init(Default::default());

    info!("Hello world!");

    // keypad start

    // Tastatură 4x4: GP7-GP10 = ROWS, GP11-GP13 + GP16 = COLS
    let row_pins = [
        Output::new(peripherals.PIN_7, Level::High),  // R1
        Output::new(peripherals.PIN_8, Level::High),  // R2
        Output::new(peripherals.PIN_9, Level::High),  // R3
        Output::new(peripherals.PIN_10, Level::High), // R4
    ];

    let col_pins = [
        Input::new(peripherals.PIN_11, Pull::Up), // C1
        Input::new(peripherals.PIN_12, Pull::Up), // C2
        Input::new(peripherals.PIN_13, Pull::Up), // C3
        Input::new(peripherals.PIN_16, Pull::Up), // C4
    ];

    // Testare simplă: detectează orice apăsare de tastă
   

    //keypad end


    // LCD START
    // LCD INIT
    // let i2c = I2c::new_blocking(
    //     peripherals.I2C0,
    //     peripherals.PIN_20, // SDA
    //     peripherals.PIN_21, // SCL
    //     Config::default(),
    // );

    // let mut lcd = Builder::new().connect_i2c(i2c, 0x27).unwrap()
    //     .with_display_mode(DisplayMode::DisplayOn)
    //     .with_dimensions(lcd1602_driver::Dimensions::LCD1602)
    //     .build().unwrap();

    // lcd.clear().unwrap();
    // lcd.write_str("Hello, world!").unwrap();


    // LCD END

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

    _spawner.spawn(scan_keypad_task(row_pins, col_pins)).unwrap();

    loop {
        Timer::after(delay).await;

        // if direction {
        //     info!("Servo la 180°");
        //     servo.set_duty_cycle(max_pulse as u16);
        // } else {
        //     info!("Servo la 0°");
        //     servo.set_duty_cycle(min_pulse as u16);
        // }

        // direction = !direction;
    }
}