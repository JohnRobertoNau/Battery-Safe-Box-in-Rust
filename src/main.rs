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


    // Micro SD start

    // use embedded_sdmmc::{Controller, VolumeIdx, SdMmcSpi, TimeSource, Timestamp, Mode, VolumeManager};
    // use embassy_rp::spi::{Spi, Config as SpiConfig};
    // use embassy_rp::peripherals::{SPI0, PIN_2, PIN_3, PIN_4, PIN_6};
    // use embassy_rp::gpio::Output;
    // use embassy_rp::peripherals::PIN_6 as CS_PIN;
    // use embedded_hal::blocking::delay::DelayMs;
    // use embedded_hal::spi::MODE_0;
    // use embassy_time::Delay;

    // struct DummyTime;

    // impl TimeSource for DummyTime {
    //     fn get_timestamp(&self) -> Timestamp {
    //         Timestamp {
    //             year_since_1970: 52,
    //             zero_indexed_month: 0,
    //             zero_indexed_day: 0,
    //             hours: 0,
    //             minutes: 0,
    //             seconds: 0,
    //         }
    //     }
    // }


    // Micro sd end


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
    // Configurare PWM pentru buzzer pasiv (2kHz)
    let mut pwm_config: PwmConfig = Default::default();
    pwm_config.divider = 250_u32.to_fixed(); // Clock divider
    pwm_config.top = 250; // Pentru 2kHz => 125MHz / (250 * 250) = 2kHz

    let mut buzzer_pwm = Pwm::new_output_a(
        peripherals.PWM_SLICE7,
        peripherals.PIN_14,
        pwm_config,
    );

    // Emitere 2 beep-uri scurte
    for _ in 0..2 {
        buzzer_pwm.set_duty_cycle(50); // 50% semnal sonor
        Timer::after(Duration::from_millis(200)).await;

        buzzer_pwm.set_duty_cycle(0); // tăcere
        Timer::after(Duration::from_millis(150)).await;
    }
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

    // let mut servo = Pwm::new_output_b(
    //     peripherals.PWM_SLICE7, 
    //     peripherals.PIN_15, 
    //     servo_config.clone()
    // );
    
    // SERVO END


    // SD START

    // let spi = Spi::new_blocking(
    //     peripherals.SPI0,
    //     peripherals.PIN_2, // SCK (GP2)
    //     peripherals.PIN_3, // MOSI (GP3)
    //     peripherals.PIN_4, // MISO (GP4)
    //     SpiConfig::default(),
    // );

    // let cs = Output::new(peripherals.PIN_6, Level::High); // CS (GP6)

    // let mut sdmmc = SdMmcSpi::new(spi, cs);

    // let mut delay = Delay;
    // match sdmmc.acquire() {
    //     Ok(_) => info!("SD card acquired."),
    //     Err(e) => {
    //         info!("Failed to acquire SD card: {:?}", defmt::Debug2Format(&e));
    //         return;
    //     }
    // }

    // match sdmmc.init() {
    //     Ok(_) => info!("SD card initialized."),
    //     Err(e) => {
    //         info!("Failed to initialize SD card: {:?}", defmt::Debug2Format(&e));
    //         return;
    //     }
    // }

    // let mut controller = Controller::new(sdmmc, DummyTime);
    // match controller.device().card_size_bytes() {
    //     Ok(size) => info!("Card size: {} bytes", size),
    //     Err(e) => info!("Failed to get card size: {:?}", defmt::Debug2Format(&e)),
    // }


    // SD END

    let delay = Duration::from_secs(1);
    let mut direction = true;

    _spawner.spawn(scan_keypad_task(row_pins, col_pins)).unwrap();

    loop {
        // Timer::after(delay).await;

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