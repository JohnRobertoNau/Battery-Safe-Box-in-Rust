#![no_std]
#![no_main]

// libraries used in this project
use embassy_executor::Spawner;
use {defmt_rtt as _, panic_probe as _};
use embassy_rp::gpio::{Output, Level};
use embassy_rp::gpio::{Input, Pull};
use embassy_rp::pwm::{Config as PwmConfig, Pwm, SetDutyCycle};
use embassy_rp::spi::{Spi, Config as SpiConfig};
use embassy_rp::i2c::{I2c, Config as I2cConfig};
use embassy_sync::channel::{Channel, Sender};
use embassy_sync::blocking_mutex::raw::NoopRawMutex;
use embassy_time::{Delay, Duration, Timer};
use static_cell::StaticCell;
use hd44780_driver::HD44780;
use heapless::String;
use defmt::*;
use fixed::traits::ToFixed;

mod irqs;

use embedded_sdmmc::{
    Controller, SdCard, VolumeIdx, Mode, Volume, BlockDevice, TimeSource, Timestamp,
};

// Dummy time source for the SD card controller
struct DummyTime;
impl TimeSource for DummyTime {
    fn get_timestamp(&self) -> Timestamp {
        Timestamp {
            year_since_1970: 55, // 2025
            zero_indexed_month: 4, // May
            zero_indexed_day: 24,
            hours: 16,
            minutes: 21,
            seconds: 0,
        }
    }
}

// keypad channel for sending key presses
static KEYPAD_CELL: StaticCell<Channel<NoopRawMutex, char, 8>> = StaticCell::new();

#[embassy_executor::task]
async fn scan_keypad_task(
    mut row_pins: [Output<'static>; 4],
    col_pins: [Input<'static>; 4],
    sender: Sender<'static, NoopRawMutex, char, 8>,
) {
    let keymap: [[char; 4]; 4] = [
        ['1', '2', '3', 'A'],
        ['4', '5', '6', 'B'],
        ['7', '8', '9', 'C'],
        ['*', '0', '#', 'D'],
    ];

    loop {
        for i in 0..4 {
            for r in row_pins.iter_mut() {
                r.set_high();
            }
            row_pins[i].set_low();
            for (j, col) in col_pins.iter().enumerate() {
                if col.is_low() {
                    let key = keymap[i][j];
                    sender.send(key).await; // send the key press
                    Timer::after(Duration::from_millis(300)).await;
                }
            }
        }
        Timer::after(Duration::from_millis(10)).await; // delay
    }
}

// buzzer beep function using PWM
async fn buzzer_beep_pwm(buzzer: &mut Pwm<'static>, top: u16, times: u8) {
    let duty = top / 2;
    for _ in 0..times {
        let _ = buzzer.set_duty_cycle(duty);  // turn on the buzzer
        Timer::after(Duration::from_millis(100)).await;
        let _ = buzzer.set_duty_cycle(0);  // turn off the buzzer
        Timer::after(Duration::from_millis(100)).await;
    }
}

// convert angle to pulse width for servo motor
fn angle_to_pulse(angle: u8, min: usize, max: usize) -> u16 {
    let pulse = min + ((max - min) * angle as usize / 180);
    pulse as u16
}

// log the attempt to a file on the SD card
fn log_attempt<D, T>(
    controller: &mut Controller<D, T>,
    volume: &mut Volume,
    msg: &str,
)
where
    D: BlockDevice,
    T: TimeSource,
{
    // open the log file in the root directory of the SD card
    if let Ok(root_dir) = controller.open_root_dir(volume) {
        match controller.open_file_in_dir(volume, &root_dir, "log.txt", Mode::ReadWriteAppend) {
            Ok(mut file) => {

                // write the message to the log file
                if controller.write(volume, &mut file, msg.as_bytes()).is_err() {
                    // warn!("Failed to write to log file");
                }
                let _ = controller.close_file(volume, file);
            }
            Err(_) => {
                // warn!("Failed to open log.txt");
            }
        }
        let _ = controller.close_dir(volume, root_dir);
    } else {
        warn!("Failed to open root dir");
    }
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // Initialize the peripherals
    let peripherals = embassy_rp::init(Default::default());

    let keypad_channel = KEYPAD_CELL.init(Channel::new());
    let sender = keypad_channel.sender();
    let receiver = keypad_channel.receiver();

    let row_pins = [
        Output::new(peripherals.PIN_7, Level::High),
        Output::new(peripherals.PIN_8, Level::High),
        Output::new(peripherals.PIN_9, Level::High),
        Output::new(peripherals.PIN_10, Level::High),
    ];

    let col_pins = [
        Input::new(peripherals.PIN_11, Pull::Up),
        Input::new(peripherals.PIN_12, Pull::Up),
        Input::new(peripherals.PIN_13, Pull::Up),
        Input::new(peripherals.PIN_16, Pull::Up),
    ];

    // initialize the buzzer PWM
    let buzzer_cfg = {
        let mut cfg = PwmConfig::default();
        cfg.top = 6250;
        cfg.divider = 10_i32.to_fixed();
        cfg
    };
    let buzzer_top = buzzer_cfg.top;
    let mut buzzer_pwm = Pwm::new_output_a(peripherals.PWM_SLICE7, peripherals.PIN_14, buzzer_cfg);

    // initialize the servo PWM
    let mut servo_config: PwmConfig = Default::default();
    servo_config.top = 0xB71A;
    servo_config.divider = 64_i32.to_fixed();

    const PERIOD_US: usize = 20_000;
    const MIN_PULSE_US: usize = 1000;
    const MAX_PULSE_US: usize = 2000;
    let min_pulse = (MIN_PULSE_US * servo_config.top as usize) / PERIOD_US;
    let max_pulse = (MAX_PULSE_US * servo_config.top as usize) / PERIOD_US;

    let mut servo = Pwm::new_output_b(peripherals.PWM_SLICE0, peripherals.PIN_17, servo_config.clone());

    _spawner.spawn(scan_keypad_task(row_pins, col_pins, sender)).unwrap();

    // Initialize the LCD display
    let scl = peripherals.PIN_21;
    let sda = peripherals.PIN_20;
    let i2c = I2c::new_blocking(peripherals.I2C0, scl, sda, I2cConfig::default());
    let mut delay = Delay;
    let address = 0x27;

    let mut lcd = match HD44780::new_i2c(i2c, address, &mut delay) {
        Ok(lcd) => lcd,
        Err(_) => {
            info!("Error to initialize LCD");
            return;
        }
    };

    lcd.reset(&mut delay).unwrap();
    lcd.clear(&mut delay).unwrap();
    lcd.write_str("Enter PIN:", &mut delay).unwrap();

    let mut pin_input = String::<8>::new();
    let correct_pin = "1234";

    // Initialize the SD card
    let mut spi_config = SpiConfig::default();
    spi_config.frequency = 1_000_000;
    let spi = Spi::new_blocking(peripherals.SPI0, peripherals.PIN_2, peripherals.PIN_3, peripherals.PIN_4, spi_config);
    let cs = Output::new(peripherals.PIN_6, Level::High);

    let mut delay = Delay;
    let sdcard = SdCard::new(spi, cs, delay.clone());

    let mut controller = Controller::new(sdcard, DummyTime);
    let mut volume = match controller.get_volume(VolumeIdx(0)) {
        Ok(v) => {
            info!("SD card mounted successfully");
            v
        }
        Err(err) => {
            match err {
                embedded_sdmmc::Error::DeviceError(_dev_err) => {
                    error!("Device error");
                }
                embedded_sdmmc::Error::FormatError(_fat_err) => {
                    error!("Format error:");
                }
                _ => {
                    error!("Another error");
                }
            }
            loop {}
        }
    };

    let mut is_unlocked = false;

    loop {
        let key = receiver.receive().await;

        if is_unlocked && key != 'D' {
            // if it is unlocked, ignore all keys except 'D'
            continue;
        }

        match key {
            '#' => {

                // check the entered PIN
                lcd.clear(&mut delay).unwrap();
                if pin_input == correct_pin {
                    lcd.write_str("Welcome!", &mut delay).unwrap();
                    buzzer_beep_pwm(&mut buzzer_pwm, buzzer_top, 2).await;

                    // unlock the servo
                    let _ = servo.set_duty_cycle(angle_to_pulse(120, min_pulse, max_pulse));
                    is_unlocked = true;
                    lcd.clear(&mut delay).unwrap();
                    lcd.write_str("Please lock it!", &mut delay).unwrap();
                } else {
                    lcd.write_str("Wrong PIN!", &mut delay).unwrap();
                    buzzer_beep_pwm(&mut buzzer_pwm, buzzer_top, 1).await;
                }

                let mut log_msg = String::<64>::new();
                let _ = log_msg.push_str(if pin_input == correct_pin { "Success PIN: " } else { "Failed PIN: " });
                let _ = log_msg.push_str(&pin_input);
                let _ = log_msg.push_str("\n");
                log_attempt(&mut controller, &mut volume, &log_msg);
                Timer::after(Duration::from_millis(100)).await;

                pin_input.clear();
                if !is_unlocked {
                    Timer::after(Duration::from_secs(2)).await;
                    lcd.clear(&mut delay).unwrap();
                    lcd.write_str("Enter PIN:", &mut delay).unwrap();
                }
            }
            '*' => {

                // clear the input
                pin_input.clear();
                lcd.clear(&mut delay).unwrap();
                lcd.write_str("Enter PIN:", &mut delay).unwrap();
            }
            'D' => {

                // lock the servo
                lcd.clear(&mut delay).unwrap();
                lcd.write_str("Locked!", &mut delay).unwrap();
                let _ = servo.set_duty_cycle(angle_to_pulse(0, min_pulse, max_pulse));
                is_unlocked = false;
                Timer::after(Duration::from_secs(2)).await;
                pin_input.clear();
                lcd.clear(&mut delay).unwrap();
                lcd.write_str("Enter PIN:", &mut delay).unwrap();
            }
            c if c.is_ascii_digit() => {

                // display the digits as '*'
                if pin_input.len() < 8 {
                    pin_input.push(c).unwrap();
                    lcd.write_str("*", &mut delay).unwrap();
                    buzzer_beep_pwm(&mut buzzer_pwm, buzzer_top, 1).await;
                }
            }
            _ => {}
        }
    }

}
