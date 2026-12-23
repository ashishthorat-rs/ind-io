# ind-io

[![CI](https://github.com/ashishthorat-rs/ind-io/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ashishthorat-rs/ind-io/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/ind-io.svg)](https://crates.io/crates/ind-io)
[![docs.rs](https://img.shields.io/docsrs/ind-io)](https://docs.rs/ind-io)

Capability-based device control for IoT and building automation, with `no_std` traits and in-memory mock backends.

`ind-io` is not related to the `industrial-io` crate, which wraps the Linux Industrial I/O (IIO) subsystem for analog hardware such as ADCs and sensors. It is not related to Industruino's IND.I/O Arduino-compatible controller or its Indio Library. `ind-io` does no analog I/O, sensor reading or data acquisition.

## Overview

Each capability trait states the contract for one thing that a device can do, such as switching the power or setting a speed. A backend is the implementation behind a capability trait. A device such as a `Fan` combines backends.

The crate has six capability traits (power, speed, light, position, media and climate), nine devices and six mock backends.

## What you can build

Use the capability traits to write device-control code that works with different device types. Compose devices from independent backends, and use in-memory mock backends to develop and test applications without physical hardware. This crate does not provide backends for real hardware, and a backend can be added only inside this crate.

## Installation

Add the crate to a Cargo project:

```sh
cargo add ind-io
```

The crate needs Rust 1.75.0 or later. Until version 1.0.0, a new minor version may change the public API.

## Example

With the mock backends, the example builds a `Fan` and an `AirConditioner`. The function `start_low` takes any type that implements both `PowerControl` and `SpeedControl`: it sets the speed `Low` and turns the power on. The example runs it on both devices and checks the power state and the speed of each:

```rust
use ind_io::mock::{MockClimate, MockPower, MockSpeed};
use ind_io::traits::{PowerControl, SpeedControl};
use ind_io::{AirConditioner, DeviceError, Fan, Speed};

fn start_low<D>(device: &mut D) -> Result<(), DeviceError>
where
    D: PowerControl + SpeedControl,
{
    device.set_speed(Speed::Low)?;
    device.turn_on()
}

fn main() -> Result<(), DeviceError> {
    let mut fan = Fan::new(MockPower::new(), MockSpeed::new());
    let mut ac = AirConditioner::new(
        MockPower::new(),
        MockSpeed::new(),
        MockClimate::new(),
    );

    start_low(&mut fan)?;
    start_low(&mut ac)?;

    assert!(fan.is_on());
    assert_eq!(fan.speed(), Speed::Low);
    assert!(ac.is_on());
    assert_eq!(ac.speed(), Speed::Low);
    Ok(())
}
```

The devices, `DeviceError` and the enums `Speed`, `ClimateMode` and `SwingMode` are re-exported at the crate root, as in `use ind_io::Fan;`. The traits and the mock backends are not, and the crate has no prelude. Import a trait from `ind_io::traits`, as in `use ind_io::traits::PowerControl;`, and a mock backend from `ind_io::mock`, as in `use ind_io::mock::MockPower;`. Method syntax on a device or a mock backend works only when the trait is in scope.

## How the crate fits together

The diagram shows the three kinds of items and the capabilities that each device combines:

```text
  your code
      |
      |  calls trait methods on a device, or passes a device to code that
      |  has a trait bound or takes a trait object
      v
  +----------------------------------------------------------------------+
  |  devices, which implement the traits of their capabilities           |
  |                                                                      |
  |    Switch            power                                           |
  |    Fan               power, speed                                    |
  |    AirPurifier       power, speed                                    |
  |    Light             power, light                                    |
  |    Curtain           power, position                                 |
  |    Television        power, media                                    |
  |    Heater            power, climate                                  |
  |    Thermostat        power, climate                                  |
  |    AirConditioner    power, speed, climate                           |
  +----------------------------------------------------------------------+
      |
      |  each call to a required method goes to the backend of its
      |  capability, through the trait of that capability
      v
  +----------------------------------------------------------------------+
  |  capability traits (sealed)                                          |
  |                                                                      |
  |    PowerControl       SpeedControl       LightControl                |
  |    PositionControl    MediaControl       ClimateControl              |
  +----------------------------------------------------------------------+
      ^
      |  a mock backend implements the trait of one capability
      |
  +----------------------------------------------------------------------+
  |  mock backends, which hold their state in memory                     |
  |                                                                      |
  |    MockPower       MockSpeed       MockLight                         |
  |    MockPosition    MockMedia       MockClimate                       |
  +----------------------------------------------------------------------+
```

A device holds one backend for each capability that it has. It implements the trait of each of those capabilities. It passes each call to a required method of a capability trait on to the backend of that capability and returns what the backend returns.

The capabilities are independent. Under the contract, setting a value of a capability other than power never changes the power state, and turning the power on or off keeps every value that was set.

## Sealed traits

The six capability traits are sealed, so only types in this crate implement them. Code outside this crate can call the trait methods on the devices and the mock backends. For those types, code can use the capability traits as generic bounds or as trait objects. Code outside this crate can also own a device in a field of a type of its own. It cannot implement a capability trait for a type of its own. A type that owns a device is a wrapper and not a device: the type itself does not satisfy a trait bound, and the devices that it owns do. Because the traits are sealed, a backend can be added only inside this crate, so a separate crate cannot provide one. A new backend is added to this crate through a contribution to the project.

## Example programs

The project repository has 17 example programs in its [`examples`](https://github.com/ashishthorat-rs/ind-io/tree/main/examples) directory. From a checkout, run one with `cargo run --example <name>`, as in `cargo run --example basic_fan`. The name of an example is its group, an underscore and its file name, and the groups are `basic`, `advanced`, `hvac` and `mep`.

Every example builds its devices from mock backends. None needs hardware, and none makes a claim about safety, certification or compliance. The readings, thresholds, schedules, ticks and increments in the examples are made up.

The examples are `std` programs: every one prints with `println!`, and some use `Vec`. The library is `no_std`. A program for a target without `std` cannot copy those calls.

## Targets and toolchain

The crate is `no_std`. The library, including the traits, the types, the devices and the mock backends, uses only `core`, and it uses neither `alloc` nor `std`. The project's continuous integration runs `cargo check --target thumbv6m-none-eabi --no-default-features` on the library, with the stable toolchain. The target `thumbv6m-none-eabi` has no operating system and no `std`. The job compiles the library only: it builds and links no binary, it does not build `examples/`, and the tests run on the host. This crate has no Cargo features.

The minimum supported Rust version is 1.75.0. The project's continuous integration runs `cargo check` and `cargo test` with that version.

The crate forbids `unsafe` code with `#![forbid(unsafe_code)]`, so the compiler rejects `unsafe` code in the source of this crate. The attribute says nothing about dependencies. Lifting the attribute needs a new decision record in the project's repository.

## Status and limits

The tests and the examples of this crate check the traits only through mock backends and through devices built from them. That does not show that real hardware can satisfy the contracts of the traits. Whether hardware can keep the values that were set across a power change has not been validated, and the limits that the traits name, such as 0 to 100 for a brightness, have not been checked against a real backend. Nothing in this crate is a claim of functional safety, certification or compliance.

## Planned direction

The capability model is designed so that it could extend beyond the nine devices to equipment such as chillers, pumps, valves and dampers in buildings. This is a planned direction, not an existing feature. This crate has no type for such equipment and no backend for real hardware, and whether the traits fit that equipment has not been validated. For example, the traits describe configured state and not measured values, and real equipment may show that more is needed.

Backends for GPIO, ESP32 and MQTT are planned. None of them is part of this crate.

## Documentation

The documentation of the published crate is on [docs.rs](https://docs.rs/ind-io). From a checkout, `cargo doc --no-deps --open` builds the documentation from the source and opens it in a browser. The front page of the documentation has sections on getting started, reading state, error handling, the mock backends and the example programs.

The decision records are in [`docs/decisions`](https://github.com/ashishthorat-rs/ind-io/tree/main/docs/decisions). [`docs/NAME-AND-POSITIONING.md`](https://github.com/ashishthorat-rs/ind-io/blob/main/docs/NAME-AND-POSITIONING.md) records what `ind-io` is called, what it claims to be, and what it does not claim.

## Contributing

Contributions of all sizes are welcome, including bug reports, documentation improvements, tests, examples, and code. Read [`CONTRIBUTING.md`](https://github.com/ashishthorat-rs/ind-io/blob/main/CONTRIBUTING.md) before you open a pull request: it explains how to set up the project, which checks to run, how to write commits and pull requests, how decision records work, and how to add a trait method or an example.

## Security

To report a security vulnerability, read [`SECURITY.md`](https://github.com/ashishthorat-rs/ind-io/blob/main/SECURITY.md). Report it privately, and do not describe it in a public issue.

## License

`ind-io` is dual-licensed under either of the following licenses, at your option:

- Apache License, Version 2.0 ([`LICENSE-APACHE`](https://github.com/ashishthorat-rs/ind-io/blob/main/LICENSE-APACHE)).
- MIT license ([`LICENSE-MIT`](https://github.com/ashishthorat-rs/ind-io/blob/main/LICENSE-MIT)).

Submit only contributions that you have the right to license under the terms of both licenses above. If a contribution includes code or other material from a third party, identify its source and applicable license in the pull request.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
