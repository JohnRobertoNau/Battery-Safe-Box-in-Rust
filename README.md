=======
## Battery Safe Box

![PMRust Lab logo](https://gitlab.cs.pub.ro/pmrust/pmrust.pages.upb.ro/-/raw/main/website/static/img/logo.svg?ref_type=heads)

This repository contains the Battery Safe Box implementation.

## Safe Box Logic Description

This project implements a secure PIN-based safe box using an embedded system written in Rust, leveraging the async Embassy framework and several peripheral drivers.

---

### Key Features

- **Keypad Input**  
  A 4x4 matrix keypad is used to input a 4-digit PIN code. The key presses are detected asynchronously and handled in a dedicated task.

- **LCD Display**  
  An HD44780-compatible LCD provides visual feedback. Messages like “Enter PIN”, “Wrong PIN!”, “Welcome!”, and “Please lock it!” guide the user.

- **Buzzer Feedback**  
  A passive buzzer emits short beeps on each keypress and different beep patterns depending on whether the entered PIN is correct or not.

- **Servo Motor Locking**  
  A servo motor acts as a lock. When the correct PIN is entered, the servo opens the safe. Pressing `D` returns it to the locked state.

- **SD Card Logging**  
  All login attempts (successful and failed) are saved to an SD card as `log.txt` using a FAT32 filesystem through the `embedded-sdmmc` crate.

---

### Code Overview

The implementation is structured around several key components and async tasks:

#### `scan_keypad_task`
An asynchronous task that continuously scans the keypad. It drives the row pins one by one and checks which column pin is pulled low. When a key is detected, it sends the character through a channel to the main task.

#### `buzzer_beep_pwm`
A helper function that activates the PWM-driven buzzer. It alternates between on and off states, creating short beeps to provide audible feedback.

#### `angle_to_pulse`
Converts an angle in degrees into a corresponding PWM duty cycle value for the servo motor. It's used to position the lock (either open or closed).

#### `log_attempt`
Appends a message to a file (`log.txt`) on the SD card, recording the result of each PIN attempt. This function handles file opening, writing, and closing.

---

### Main Function Flow

The `main` function initializes all peripherals (GPIO, PWM, I2C, SPI, LCD, SD card, etc.) and starts the keypad scanning task. Then, it enters a loop where it processes keypad input:

1. **Idle State:**
   - Waits for keypad input via an async channel.
   - Accepts numeric input up to 8 digits and displays `*` characters.

2. **PIN Check (`#` key):**
   - Compares the entered PIN to the hardcoded correct PIN (`1234`).
   - If correct:
     - Activates the servo to open the safe.
     - Displays “Welcome!” and then “Please lock it!”.
     - Prevents further input until the user presses `D` to lock.
     - Logs the attempt as success.
   - If incorrect:
     - Displays “Wrong PIN!” and plays a short error beep.
     - Logs the attempt as failure.

3. **Reset (`*` key):**
   - Clears the current input and resets the LCD.

4. **Lock (`D` key):**
   - Moves the servo to the locked position.
   - Resets the system state, allowing for new PIN entries.


## Project structure

```txt
.
├── Cargo.toml
├── README.md
├── build.rs
├── cyw43-firmware
│   ├── 43439A0.bin
│   ├── 43439A0_btfw.bin
│   ├── 43439A0_clm.bin
│   ├── LICENSE-permissive-binary-license-1.0.txt
│   └── README.md
├── embassy-lab-utils
│   ├── Cargo.toml
│   └── src
│       ├── lib.rs
│       └── wifi.rs
├── kicad_schematic
│   └── sch1
│       ├── fp-info-cache
│       ├── sch1
│       ├── sch1.kicad_prl
│       ├── sch1-backups
│       └── kicad_hardware_pm
│           └── sch1.svg
├── memory.x
├── rust-toolchain.toml
└── src
    ├── irqs.rs
    └── main.rs

```
The kicad_schematic folder contains the circuit schematic and layout files for the safe box project, including a rendered .svg schematic in kicad_hardware_pm/sch1.svg.

- `src` contains the source code for thw project.
    - `main.rs` contains the source code for the safe box implementation.

    This safe box system uses a 4x4 matrix keypad to enter a user PIN, a servo motor to control physical access, an I2C LCD display for user interaction, a passive buzzer for auditory feedback, and an SPI-connected SD card for logging access attempts. The project runs on a Raspberry Pi Pico using the Embassy asynchronous framework.

    ### Features:
    - **PIN Verification**: User enters a PIN (max 8 digits). Correct entry unlocks the servo.
    - **Access Feedback**:
        - LCD displays prompts like `"Enter PIN:"`, `"Welcome!"`, `"Wrong PIN!"`, `"Locked!"`, or `"Please lock it!"`.
        - Buzzer beeps once on key press and on incorrect PIN; twice on correct PIN.
    - **Logging**: All PIN attempts (success or failure) are stored on the SD card (`log.txt`).
    - **Safety Lock**: Once the safe is open, no further PIN inputs are accepted until the user locks it again by pressing the `D` key.

    ### GPIO Configuration:
    | Component     | Purpose        | Pins Used         |
    |---------------|----------------|-------------------|
    | Keypad (4x4)  | Input          | GPIO 7–10 (rows), 11–13,16 (cols) |
    | LCD (I2C)     | Display        | GPIO 20 (SDA), 21 (SCL) |
    | Buzzer        | PWM Feedback   | GPIO 14           |
    | Servo Motor   | Lock Mechanism | GPIO 17           |
    | SD Card (SPI) | Logging        | GPIO 2 (MOSI), 3 (MISO), 4 (SCK), 6 (CS) |

    ### Dependencies:
    - `embassy` for async execution.
    - `hd44780-driver` for LCD communication.
    - `embedded-sdmmc` for FAT32 filesystem access.

    ---

    - `irqs.rs` contains the definition of the `Irqs` struct that binds the interrupt ids to their handlers.
- `embassy-lab-utils` is a helper crate that contains functions and types that act as wrappers over `embassy`'s
and `embedded-hal` more complex routines.
- `cyw43-firmware` contains the firmware for the WiFi and BLE chip. It is already loaded by the `init_wifi` function
from the `embassy-lab-utils` crate.

To better understand how Rust Embedded projects are set up, please read the [debug lab](https://pmrust.pages.upb.ro/docs/acs_cc/lab/01).

## How to build and run

Make sure you have all prerequisites installed properly, as shown in the [lab tutorial](https://pmrust.pages.upb.ro/docs/acs_cc/tutorials/embassy).

The project can be built for the `thumbv8m.main-none-eabihf` target, by running in the project's root:

```shell
cargo build
```

This project is set up to automatically run `probe-rs` in order to flash the lab's board, you can simply run in the project's root:

```shell
cargo run
```