//! Capability-based device control for IoT and building automation, with
//! `no_std` traits and in-memory mock backends.
//!
//! Each capability trait states the contract for one thing that a device can
//! do, such as switching the power or setting a speed. A backend is the
//! implementation behind a capability trait. A device such as a [`Fan`]
//! combines backends, one for each capability that it has, and it implements
//! the trait of each of those capabilities. Code that controls a device can
//! take such a trait as a generic bound or as a trait object, and it then works
//! with any device that implements the trait. A device built from mock
//! backends, which hold their state in memory, needs no hardware. This crate
//! does not provide backends for real hardware.
//!
//! The crate has five public modules:
//!
//! * [`traits`] has the six capability traits;
//! * [`devices`] has the nine devices;
//! * [`mock`] has the six mock backends;
//! * [`error`] has [`DeviceError`];
//! * [`types`] has [`Speed`], [`ClimateMode`] and [`SwingMode`].
//!
//! # Getting started
//!
//! The devices, [`DeviceError`] and the enums [`Speed`], [`ClimateMode`] and
//! [`SwingMode`] are re-exported at the crate root, as in `use ind_io::Fan;`.
//! The traits and the mock backends are not, and the crate has no prelude.
//! Import a trait from [`traits`], as in `use ind_io::traits::PowerControl;`,
//! and a mock backend from [`mock`], as in `use ind_io::mock::MockPower;`.
//! Method syntax on a device or a mock backend works only when the trait is in
//! scope; see [importing the traits].
//!
//! With the mock backends, the example builds a [`Fan`] and an
//! [`AirConditioner`]. The function `start_low` takes any type that implements
//! both [`PowerControl`] and [`SpeedControl`]: it sets the speed `Low` and
//! turns the power on. The example runs it on both devices and checks the power
//! state and the speed of each:
//!
//! ```
//! use ind_io::mock::{MockClimate, MockPower, MockSpeed};
//! use ind_io::traits::{PowerControl, SpeedControl};
//! use ind_io::{AirConditioner, DeviceError, Fan, Speed};
//!
//! fn start_low<D>(device: &mut D) -> Result<(), DeviceError>
//! where
//!     D: PowerControl + SpeedControl,
//! {
//!     device.set_speed(Speed::Low)?;
//!     device.turn_on()
//! }
//!
//! let mut fan = Fan::new(MockPower::new(), MockSpeed::new());
//! let mut ac = AirConditioner::new(
//!     MockPower::new(),
//!     MockSpeed::new(),
//!     MockClimate::new(),
//! );
//!
//! start_low(&mut fan)?;
//! start_low(&mut ac)?;
//!
//! assert!(fan.is_on());
//! assert_eq!(fan.speed(), Speed::Low);
//! assert!(ac.is_on());
//! assert_eq!(ac.speed(), Speed::Low);
//! # Ok::<(), ind_io::DeviceError>(())
//! ```
//!
//! The next three examples import, from the crate root, the trait
//! [`PowerControl`], the mock backend [`MockPower`] and the contents of a
//! `prelude` module. None of them compiles:
//!
//! ```compile_fail,E0432
//! use ind_io::PowerControl;
//! ```
//!
//! ```compile_fail,E0432
//! use ind_io::MockPower;
//! ```
//!
//! ```compile_fail,E0432
//! use ind_io::prelude::*;
//! ```
//!
//! Each device is also at `ind_io::devices`, [`DeviceError`] is also at
//! `ind_io::error`, and the three enums are also at `ind_io::types`. Both paths
//! are public, and the two paths of an item name the same type. The example
//! builds each device through `ind_io::devices` and binds it to its type at the
//! crate root, and it does the same for the error and for each enum. It
//! compiles only when the two paths name the same type:
//!
//! ```
//! use ind_io::mock::{
//!     MockClimate, MockLight, MockMedia, MockPosition, MockPower, MockSpeed,
//! };
//! use ind_io::{
//!     AirConditioner, AirPurifier, ClimateMode, Curtain, DeviceError, Fan,
//!     Heater, Light, Speed, SwingMode, Switch, Television, Thermostat,
//! };
//!
//! let _: Switch<MockPower> = ind_io::devices::Switch::new(MockPower::new());
//! let _: Fan<MockPower, MockSpeed> =
//!     ind_io::devices::Fan::new(MockPower::new(), MockSpeed::new());
//! let _: AirPurifier<MockPower, MockSpeed> =
//!     ind_io::devices::AirPurifier::new(MockPower::new(), MockSpeed::new());
//! let _: Light<MockPower, MockLight> =
//!     ind_io::devices::Light::new(MockPower::new(), MockLight::new());
//! let _: Curtain<MockPower, MockPosition> =
//!     ind_io::devices::Curtain::new(MockPower::new(), MockPosition::new());
//! let _: Television<MockPower, MockMedia> =
//!     ind_io::devices::Television::new(MockPower::new(), MockMedia::new());
//! let _: Heater<MockPower, MockClimate> =
//!     ind_io::devices::Heater::new(MockPower::new(), MockClimate::new());
//! let _: Thermostat<MockPower, MockClimate> =
//!     ind_io::devices::Thermostat::new(MockPower::new(), MockClimate::new());
//! let _: AirConditioner<MockPower, MockSpeed, MockClimate> =
//!     ind_io::devices::AirConditioner::new(
//!         MockPower::new(),
//!         MockSpeed::new(),
//!         MockClimate::new(),
//!     );
//!
//! let _: DeviceError = ind_io::error::DeviceError::InvalidInput;
//! let _: Speed = ind_io::types::Speed::Low;
//! let _: ClimateMode = ind_io::types::ClimateMode::Cool;
//! let _: SwingMode = ind_io::types::SwingMode::Off;
//! ```
//!
//! # How the crate fits together
//!
//! The six capabilities are power, speed, light, position, media and climate.
//! Power switches a device on and off. Speed sets a [`Speed`], light sets a
//! brightness, and position sets a position from 0 to 100 percent. Media
//! changes the channel, the volume and the mute state, and climate sets the
//! target temperature, the climate mode and the swing mode.
//!
//! A device holds one backend for each capability that it has. It implements
//! the trait of each of those capabilities. It passes each call to a required
//! method of a capability trait on to the backend of that capability and
//! returns what the backend returns. A device does not pass calls to the
//! default methods `toggle`, `reset`, `toggle_mute`, `open`, `close`, `is_open`
//! and `is_closed` on to its backends. A device runs each of them on its own
//! required methods. A mock backend implements the trait of one capability. A
//! device implements the capability traits, so it can also serve as a backend
//! of another device. The diagram shows the three kinds of items and the
//! capabilities that each device combines:
//!
//! ```text
//!   your code
//!       |
//!       |  calls trait methods on a device, or passes a device to code that
//!       |  has a trait bound or takes a trait object
//!       v
//!   +----------------------------------------------------------------------+
//!   |  devices, which implement the traits of their capabilities           |
//!   |                                                                      |
//!   |    Switch            power                                           |
//!   |    Fan               power, speed                                    |
//!   |    AirPurifier       power, speed                                    |
//!   |    Light             power, light                                    |
//!   |    Curtain           power, position                                 |
//!   |    Television        power, media                                    |
//!   |    Heater            power, climate                                  |
//!   |    Thermostat        power, climate                                  |
//!   |    AirConditioner    power, speed, climate                           |
//!   +----------------------------------------------------------------------+
//!       |
//!       |  each call to a required method goes to the backend of its
//!       |  capability, through the trait of that capability
//!       v
//!   +----------------------------------------------------------------------+
//!   |  capability traits (sealed)                                          |
//!   |                                                                      |
//!   |    PowerControl       SpeedControl       LightControl                |
//!   |    PositionControl    MediaControl       ClimateControl              |
//!   +----------------------------------------------------------------------+
//!       ^
//!       |  a mock backend implements the trait of one capability
//!       |
//!   +----------------------------------------------------------------------+
//!   |  mock backends, which hold their state in memory                     |
//!   |                                                                      |
//!   |    MockPower       MockSpeed       MockLight                         |
//!   |    MockPosition    MockMedia       MockClimate                       |
//!   +----------------------------------------------------------------------+
//! ```
//!
//! With the mock backends, the example builds every device and every mock
//! backend. For each capability, it puts the devices that the diagram lists for
//! the capability, and the mock backend of the capability, into an array of
//! trait objects. It compiles only when each of them implements the trait of
//! the capability:
//!
//! ```
//! use ind_io::mock::{
//!     MockClimate, MockLight, MockMedia, MockPosition, MockPower, MockSpeed,
//! };
//! use ind_io::traits::{
//!     ClimateControl, LightControl, MediaControl, PositionControl,
//!     PowerControl, SpeedControl,
//! };
//! use ind_io::{
//!     AirConditioner, AirPurifier, Curtain, Fan, Heater, Light, Switch,
//!     Television, Thermostat,
//! };
//!
//! let mock_power = MockPower::new();
//! let mock_speed = MockSpeed::new();
//! let mock_light = MockLight::new();
//! let mock_position = MockPosition::new();
//! let mock_media = MockMedia::new();
//! let mock_climate = MockClimate::new();
//!
//! let switch = Switch::new(MockPower::new());
//! let fan = Fan::new(MockPower::new(), MockSpeed::new());
//! let purifier = AirPurifier::new(MockPower::new(), MockSpeed::new());
//! let light = Light::new(MockPower::new(), MockLight::new());
//! let curtain = Curtain::new(MockPower::new(), MockPosition::new());
//! let tv = Television::new(MockPower::new(), MockMedia::new());
//! let heater = Heater::new(MockPower::new(), MockClimate::new());
//! let thermostat = Thermostat::new(MockPower::new(), MockClimate::new());
//! let ac = AirConditioner::new(
//!     MockPower::new(),
//!     MockSpeed::new(),
//!     MockClimate::new(),
//! );
//!
//! let _: [&dyn PowerControl; 10] = [
//!     &mock_power,
//!     &switch,
//!     &fan,
//!     &purifier,
//!     &light,
//!     &curtain,
//!     &tv,
//!     &heater,
//!     &thermostat,
//!     &ac,
//! ];
//! let _: [&dyn SpeedControl; 4] = [&mock_speed, &fan, &purifier, &ac];
//! let _: [&dyn LightControl; 2] = [&mock_light, &light];
//! let _: [&dyn PositionControl; 2] = [&mock_position, &curtain];
//! let _: [&dyn MediaControl; 2] = [&mock_media, &tv];
//! let _: [&dyn ClimateControl; 4] =
//!     [&mock_climate, &heater, &thermostat, &ac];
//! ```
//!
//! See [devices] for what a device adds, for the default methods and for
//! devices as backends, and [mock backends] for what the mock backends have in
//! common.
//!
//! # Independent capabilities
//!
//! The capabilities are independent. Under the contract, setting a value of a
//! capability other than power never changes the power state, and turning the
//! power on or off keeps every value that was set. [`Speed::Off`], a brightness
//! of 0, a position of 0 and a volume of 0 are levels of their own capability,
//! not power states, and a device can be on at any of them. [`reset`] is a
//! power cycle, not a factory reset: it turns the device off and then on, and a
//! successful `reset` leaves the device on and keeps the values that were set.
//!
//! The mock backends keep the values that were set when the power is turned
//! off, on and off again; see [independent capabilities]. Under the contract, a
//! power change that cannot keep the values is reported as a [`DeviceError`],
//! not as success. [`MockPower`] never fails a power change, so no example
//! shows that error.
//!
//! # Sealed traits
//!
//! The six capability traits are sealed, so only types in this crate implement
//! them. Code outside this crate can call the trait methods on the devices and
//! the mock backends, use a trait as a generic bound or as a trait object for
//! those types, and own a device in a field of a type of its own. It cannot
//! implement a capability trait for a type of its own. A type that owns a
//! device is a wrapper and not a device: the type itself does not satisfy a
//! trait bound, and the devices that it owns do. Because the traits are sealed,
//! a backend can be added only inside this crate, so a separate crate cannot
//! provide one. A new backend is added to this crate through a contribution to
//! the project. The examples in the [sealed traits] section of the [`traits`]
//! page show that a type of your own cannot implement a capability trait, and
//! that a type that owns two devices does not satisfy a trait bound while its
//! devices do.
//!
//! # Trait objects
//!
//! Each of the six traits can be used as a trait object, such as
//! `&mut dyn PowerControl`. No default method has a `Self: Sized` clause, so
//! the default methods `toggle`, `reset`, `toggle_mute`, `open`, `close`,
//! `is_open` and `is_closed` can be called on a trait object as well. The
//! examples in the [trait objects] section of the [`traits`] page use every
//! trait and every default method through a trait object.
//!
//! # Reading state
//!
//! A getter returns a plain value, not a `Result`, so it cannot fail. The value
//! is the state that the backend holds, such as the last speed that was set,
//! and not a measurement: [`ClimateControl::temperature`], for example, is the
//! target temperature, not the temperature of a room. This crate does not read
//! sensors and has no control strategy. The API does not promise a fresh
//! reading from hardware, so a getter may not show a change made outside the
//! library. See [reading state].
//!
//! # Error handling
//!
//! [`DeviceError`] is the only error type. Every fallible method of the
//! capability traits, and of the devices that implement them, returns
//! `Result<(), DeviceError>`. A device returns errors from the backend of the
//! capability being called, unchanged. The mock backends return an error only
//! from a setter that rejects a value, and the error is
//! [`DeviceError::InvalidInput`].
//!
//! The enum is `#[non_exhaustive]`, so a `match` in another crate needs a
//! wildcard arm. Match on the variant, not on the text of the `Display` output,
//! which may be reworded; see [matching on an error].
//!
//! `DeviceError` does not implement the `Error` trait, so `?` cannot convert it
//! into a `Box<dyn Error>`. This crate is `no_std`, so the trait would be
//! `core::error::Error`, which needs Rust 1.81. That is above the minimum
//! supported Rust version of this crate, 1.75.0. See [the `Error` trait]. The
//! example converts the error with `?` in a function that returns
//! `Box<dyn Error>`. It does not compile:
//!
//! ```compile_fail,E0277
//! # use ind_io::DeviceError;
//! # fn convert() -> Result<(), Box<dyn std::error::Error>> {
//! Err(DeviceError::InvalidInput)?;
//! # Ok(())
//! # }
//! ```
//!
//! A sequence of calls is not a transaction. When a later call returns an
//! error, the earlier calls have taken effect, and nothing undoes them. With
//! the mock backends, the example runs two calls in order on a [`Television`]:
//! it sets channel 7, and then it sets a volume of 101, which the backend
//! rejects with [`DeviceError::InvalidInput`]. The channel stays at 7, and the
//! rejected value leaves the volume as it was:
//!
//! ```
//! use ind_io::mock::{MockMedia, MockPower};
//! use ind_io::traits::MediaControl;
//! use ind_io::{DeviceError, Television};
//!
//! fn evening<D>(device: &mut D, volume: u8) -> Result<(), DeviceError>
//! where
//!     D: MediaControl,
//! {
//!     device.set_channel(7)?;
//!     device.set_volume(volume)
//! }
//!
//! let mut tv = Television::new(MockPower::new(), MockMedia::new());
//! tv.set_channel(3)?;
//! tv.set_volume(20)?;
//!
//! assert_eq!(evening(&mut tv, 101), Err(DeviceError::InvalidInput));
//! assert_eq!(tv.channel(), 7);
//! assert_eq!(tv.volume(), 20);
//! # Ok::<(), ind_io::DeviceError>(())
//! ```
//!
//! # Mock backends
//!
//! The six mock backends hold their state in memory and use only `core`:
//! [`MockPower`], [`MockSpeed`], [`MockLight`], [`MockPosition`], [`MockMedia`]
//! and [`MockClimate`]. [`MockPower`] holds the power state. Every other mock
//! backend holds the values of its own capability and no power state. It
//! accepts a valid value whether the device is on or off, and changing the
//! power state does not change the values it holds; see
//! [independent capabilities]. The [`mock`] page lists the state in which `new`
//! creates each of them.
//!
//! The variants `HardwareFailure`, `NotSupported` and `Timeout` are
//! [provisional]: no type in this crate returns them. Mock backends cannot be
//! configured to return these errors on request. Because the traits are
//! [sealed], code outside this crate cannot implement its own backend.
//! Consequently, tests outside this crate cannot make a backend return these
//! variants.
//!
//! # Example programs
//!
//! The project repository has 17 example programs in its [`examples`]
//! directory. From a checkout, run one with `cargo run --example <name>`, as
//! in `cargo run --example basic_fan`. The names are:
//!
//! * `basic_switch`, `basic_fan`, `basic_light`, `basic_television` and
//!   `basic_air_conditioner` each build one device from mock backends and check
//!   what it does;
//! * `advanced_air_purifier`, `advanced_curtain`, `advanced_heater` and
//!   `advanced_thermostat` each add application logic, such as an automatic
//!   mode, a schedule or a limit, to one device;
//! * `advanced_all_devices` uses all nine devices through the capability
//!   traits, and `advanced_custom_device` defines a type of its own that owns a
//!   `Fan` and a `Light`;
//! * `hvac_air_handling_unit`, `hvac_chiller`, `hvac_thermostat`,
//!   `mep_building_floor`, `mep_pump` and `mep_valve` use devices in made-up
//!   scenarios from buildings: an air handling unit, a chiller, zone
//!   thermostats, the electrical loads of a floor, a duty pump station and a
//!   bypass between two valves.
//!
//! Every example builds its devices from mock backends. None needs hardware,
//! and none makes a claim about safety, certification or compliance. The
//! readings, thresholds, schedules, ticks and increments in the examples are
//! made up.
//!
//! Some examples apply an application rule: an airflow check, a restart
//! lockout, a lead rotation or load shedding. Each rule is application logic
//! over reported or cached state, or over simulated ticks. None is a safety
//! interlock, protection for a compressor or a pump, or a demand-limiting
//! system. This crate does not measure airflow, water temperature, flow,
//! pressure, power or run time. The `advanced_thermostat` example switches
//! heating on and off around its target with hysteresis over a simulated room
//! temperature; the control logic is application code. The `advanced_heater`
//! example applies an upper limit of 30 degrees Celsius before it sets a
//! target, and it rejects a target above that limit with
//! [`DeviceError::InvalidInput`]. That limit is illustrative application
//! policy, not a recommended safety standard or a hardware safety guarantee.
//!
//! The crate has no type for a chiller, a pump, a valve or a damper, and no
//! example claims that one exists. Where an example needs one, it uses the
//! device that has the capability: a [`Curtain`] for its position as a damper
//! or a valve, a [`Fan`] as a supply fan or a pump, an [`AirConditioner`] as a
//! chiller and a [`Heater`] as a coil.
//!
//! The examples are `std` programs: every one prints with `println!`, and some
//! use `Vec`. The library is `no_std`. A program for a target without `std`
//! cannot copy those calls.
//!
//! # Targets and toolchain
//!
//! The crate is `no_std`. The library, including the traits, the types, the
//! devices and the mock backends, uses only `core`, and it uses neither `alloc`
//! nor `std`. The project's continuous integration runs
//! `cargo check --target thumbv6m-none-eabi --no-default-features` on the
//! library, with the stable toolchain. The target `thumbv6m-none-eabi` has no
//! operating system and no `std`. The job compiles the library only: it builds
//! and links no binary, it does not build `examples/`, and the tests run on the
//! host. This crate has no Cargo features.
//!
//! The minimum supported Rust version is 1.75.0. The project's continuous
//! integration runs `cargo check` and `cargo test` with that version.
//!
//! The crate forbids `unsafe` code with `#![forbid(unsafe_code)]`, so the
//! compiler rejects `unsafe` code in the source of this crate. The attribute
//! says nothing about dependencies. Lifting the attribute needs a new decision
//! record in the [project's repository].
//!
//! # Status and limits
//!
//! The tests and the examples of this crate check the traits through mock
//! backends and through devices built from them. That does not show that real
//! hardware can satisfy the contracts of the traits. Whether hardware can keep
//! the values that were set across a power change has not been validated, and
//! the limits that the traits name, such as 0 to 100 for a brightness, have not
//! been checked against a real backend. Nothing in this crate is a claim of
//! functional safety, certification or compliance.
//!
//! # Design direction
//!
//! The capability model has a design direction beyond the nine devices:
//! equipment such as chillers, pumps, valves and dampers in buildings. It is a
//! direction and not a feature. This crate has no type for such equipment and
//! no backend for real hardware, and whether the traits fit that equipment has
//! not been validated. For example, the traits describe configured state and
//! not measured values, and real equipment may show that more is needed.
//!
//! Backends for GPIO, ESP32 and MQTT are planned. None of them is part of this
//! crate.
//!
//! [`PowerControl`]: crate::traits::PowerControl
//! [`SpeedControl`]: crate::traits::SpeedControl
//! [`reset`]: crate::traits::PowerControl::reset
//! [`ClimateControl::temperature`]: crate::traits::ClimateControl::temperature
//! [`MockPower`]: crate::mock::MockPower
//! [`MockSpeed`]: crate::mock::MockSpeed
//! [`MockLight`]: crate::mock::MockLight
//! [`MockPosition`]: crate::mock::MockPosition
//! [`MockMedia`]: crate::mock::MockMedia
//! [`MockClimate`]: crate::mock::MockClimate
//! [devices]: crate::devices
//! [mock backends]: crate::mock
//! [importing the traits]: crate::traits#importing-the-traits
//! [independent capabilities]: crate::traits#independent-capabilities
//! [sealed traits]: crate::traits#sealed-traits
//! [sealed]: crate::traits#sealed-traits
//! [trait objects]: crate::traits#trait-objects
//! [reading state]: crate::traits#reading-state
//! [matching on an error]: crate::DeviceError#matching-on-an-error
//! [the `Error` trait]: crate::DeviceError#the-error-trait
//! [provisional]: crate::DeviceError#provisional-variants
//! [`examples`]: https://github.com/ashishthorat-rs/ind-io/tree/main/examples
//! [project's repository]: https://github.com/ashishthorat-rs/ind-io

#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

// modules
pub mod devices;
pub mod error;
pub mod mock;
pub mod traits;
pub mod types;

pub use devices::{
    AirConditioner, AirPurifier, Curtain, Fan, Heater, Light, Switch, Television, Thermostat,
};
pub use error::DeviceError;
pub use types::{ClimateMode, Speed, SwingMode};

// Runs the Rust code blocks of the README as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

// Fails if one of the public enums loses `#[non_exhaustive]`. A doctest is a
// crate of its own, so the compiler needs each `_` arm below only while the
// enum has the attribute. Without it, the arm is unreachable, and the denied
// lint turns that into an error. Add a new variant to the list of its enum, or
// this no longer notices the loss of the attribute.
/// ```
/// #![deny(unreachable_patterns)]
/// use ind_io::{ClimateMode, DeviceError, Speed, SwingMode};
///
/// fn speed(value: Speed) {
///     match value {
///         Speed::Off | Speed::Low | Speed::Medium => {}
///         Speed::High | Speed::Turbo => {}
///         _ => {}
///     }
/// }
///
/// fn climate_mode(value: ClimateMode) {
///     match value {
///         ClimateMode::Cool | ClimateMode::Heat | ClimateMode::Dry => {}
///         ClimateMode::Fan | ClimateMode::Auto => {}
///         _ => {}
///     }
/// }
///
/// fn swing_mode(value: SwingMode) {
///     match value {
///         SwingMode::Off | SwingMode::Vertical => {}
///         SwingMode::Horizontal | SwingMode::Both => {}
///         _ => {}
///     }
/// }
///
/// fn device_error(value: DeviceError) {
///     match value {
///         DeviceError::HardwareFailure | DeviceError::InvalidInput => {}
///         DeviceError::NotSupported | DeviceError::Timeout => {}
///         _ => {}
///     }
/// }
/// ```
#[cfg(doctest)]
struct PublicEnumsAreNonExhaustive;
