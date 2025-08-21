# DS1307 RTC Examples

This directory contains example projects for the DS1307 Real-Time Clock chip. Projects in this directory are built to run on the **ESP32 DevKit v1** board.

Each subfolder is a standalone example showing different DS1307 operations like setting time, reading time, using memory storage, or generating square waves.

## Usage

Each example is a separate Cargo package. You can build and flash any example directly to your ESP32 DevKit board.

### Prerequisites

- Install [esp-hal development tools](https://docs.espressif.com/projects/rust/book/installation/index.html/)
- Set up your environment with the appropriate toolchain
- Connect your ESP32 DevKit v1 via USB

## Hardware Setup

### Required Components

- ESP32 DevKit v1
- DS1307 RTC module

### Wiring Connections

| ESP32 Pin | DS1307 Pin | Description    |
|-----------|------------|----------------|
| GPIO21    | SDA        | I2C Data       |
| GPIO22    | SCL        | I2C Clock      |
| 3.3V      | VCC        | Power supply   |
| GND       | GND        | Ground         |

> **Note**: These pin assignments can be modified in each example's source code.

## Running an Example

To build and flash an individual example to your ESP32 board, run:

```sh
# Ensure you are inside ds1307-examples/esp32 folder when you run this command

cargo run --package basic-time
```

Replace `basic-time` with any other package name such as `power-control`, `nvram-storage`, `square-wave`, etc.

## Available Examples

- `basic-time` - Set and read date/time
- `power-control` - Start/stop the clock
- `nvram-storage` - Use the 56 bytes of memory
- `square-wave` - Generate different frequency signals
- `output-control` - Control the output pin
