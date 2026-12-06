//! The devices: types that combine backends and implement the capability
//! traits.
//!
//! A device takes one backend for each capability that it combines, and it
//! implements the trait of each of those capabilities:
//!
//! * [`Switch`] implements [`PowerControl`];
//! * [`Fan`] and [`AirPurifier`] implement [`PowerControl`] and
//!   [`SpeedControl`];
//! * [`Light`] implements [`PowerControl`] and [`LightControl`];
//! * [`Curtain`] implements [`PowerControl`] and [`PositionControl`];
//! * [`Television`] implements [`PowerControl`] and [`MediaControl`];
//! * [`Heater`] and [`Thermostat`] implement [`PowerControl`] and
//!   [`ClimateControl`];
//! * [`AirConditioner`] implements [`PowerControl`], [`SpeedControl`] and
//!   [`ClimateControl`].
//!
//! Each device is defined in a submodule of its own, such as `devices::fan`,
//! and re-exported here. The devices are also re-exported at the crate root, so
//! `ind_io::Fan` and `ind_io::devices::Fan` name the same type. This crate
//! provides a mock backend for each capability; see [mock backends].
//!
//! # Building a device
//!
//! The only inherent method of a device is `new`. It takes one backend for each
//! capability of the device, in the order of the device's type parameters: the
//! power backend first, then the backend of each other capability. `new`
//! requires each backend to implement the trait of its capability. An
//! [`AirConditioner`], for example, takes a power backend, a speed backend and
//! a climate backend, in that order. Every other capability operation of a
//! device is a method of a capability trait, and method syntax on a device
//! works only when the trait is in scope; see [importing the traits].
//!
//! # What a device adds
//!
//! A device adds no behavior of its own. It passes each call to a required
//! method of a capability trait on to the backend of that capability and
//! returns what the backend returns. A device returns errors from the backend
//! of the capability being called, unchanged. The mock backends return an
//! error only from a setter that rejects a value, and the error is
//! [`DeviceError::InvalidInput`]; see [mock backends].
//!
//! A device does not pass calls to the default methods `toggle`, `reset`,
//! `toggle_mute`, `open`, `close`, `is_open` and `is_closed` on to its
//! backends. A device runs each of them on its own required methods.
//!
//! With the mock backends, the example builds all nine devices, each with the
//! power off and with the power on. Every device has the methods that change
//! the power. The example runs `turn_on`, `turn_off`, `toggle` and `reset`
//! from each power state on every device and on a bare [`MockPower`], and
//! checks that every call on a device returns the same result as the same call
//! on the bare [`MockPower`] and leaves the same power state:
//!
//! ```
//! use ind_io::mock::{
//!     MockClimate, MockLight, MockMedia, MockPosition, MockPower, MockSpeed,
//! };
//! use ind_io::traits::PowerControl;
//! use ind_io::{
//!     AirConditioner, AirPurifier, Curtain, DeviceError, Fan, Heater, Light,
//!     Switch, Television, Thermostat,
//! };
//!
//! type Trace = Vec<(Result<(), DeviceError>, bool)>;
//!
//! // Runs every power method from each power state. Records the result of each
//! // call and the power state after it.
//! fn trace<D: PowerControl>(subject: &mut D) -> Trace {
//!     let calls: [fn(&mut D) -> Result<(), DeviceError>; 8] = [
//!         D::turn_on,
//!         D::turn_on,
//!         D::turn_off,
//!         D::turn_off,
//!         D::toggle,
//!         D::toggle,
//!         D::reset,
//!         D::reset,
//!     ];
//!     let mut record = Vec::new();
//!     for call in calls {
//!         record.push((call(subject), subject.is_on()));
//!     }
//!     record
//! }
//!
//! for on in [false, true] {
//!     let power = || MockPower::with_state(on);
//!     let expected = trace(&mut power());
//!
//!     let mut switch = Switch::new(power());
//!     assert_eq!(trace(&mut switch), expected);
//!
//!     let mut fan = Fan::new(power(), MockSpeed::new());
//!     assert_eq!(trace(&mut fan), expected);
//!
//!     let mut purifier = AirPurifier::new(power(), MockSpeed::new());
//!     assert_eq!(trace(&mut purifier), expected);
//!
//!     let mut light = Light::new(power(), MockLight::new());
//!     assert_eq!(trace(&mut light), expected);
//!
//!     let mut curtain = Curtain::new(power(), MockPosition::new());
//!     assert_eq!(trace(&mut curtain), expected);
//!
//!     let mut tv = Television::new(power(), MockMedia::new());
//!     assert_eq!(trace(&mut tv), expected);
//!
//!     let mut heater = Heater::new(power(), MockClimate::new());
//!     assert_eq!(trace(&mut heater), expected);
//!
//!     let mut thermostat = Thermostat::new(power(), MockClimate::new());
//!     assert_eq!(trace(&mut thermostat), expected);
//!
//!     let mut ac =
//!         AirConditioner::new(power(), MockSpeed::new(), MockClimate::new());
//!     assert_eq!(trace(&mut ac), expected);
//! }
//! ```
//!
//! # Devices as backends
//!
//! A device implements the capability traits, so it can also serve as a
//! backend of another device. For example, a [`Fan`] implements
//! [`PowerControl`], so it can be the power backend of a [`Thermostat`]. The
//! crate does not require this. The thermostat uses the fan only through
//! [`PowerControl`], and the fan passes each call on to its own power backend.
//!
//! With the mock backends, the example builds a [`Thermostat`] whose power
//! backend is a [`Fan`] that is on. It checks that the thermostat is on at the
//! start, off after `turn_off`, on after `turn_on`, off after `toggle` and on
//! after `reset`:
//!
//! ```
//! use ind_io::mock::{MockClimate, MockPower, MockSpeed};
//! use ind_io::traits::PowerControl;
//! use ind_io::{Fan, Thermostat};
//!
//! let fan = Fan::new(MockPower::with_state(true), MockSpeed::new());
//! let mut thermostat = Thermostat::new(fan, MockClimate::new());
//! assert!(thermostat.is_on());
//!
//! thermostat.turn_off()?;
//! assert!(!thermostat.is_on());
//!
//! thermostat.turn_on()?;
//! assert!(thermostat.is_on());
//!
//! thermostat.toggle()?;
//! assert!(!thermostat.is_on());
//!
//! thermostat.reset()?;
//! assert!(thermostat.is_on());
//! # Ok::<(), ind_io::DeviceError>(())
//! ```
//!
//! [`PowerControl`]: crate::traits::PowerControl
//! [`SpeedControl`]: crate::traits::SpeedControl
//! [`LightControl`]: crate::traits::LightControl
//! [`PositionControl`]: crate::traits::PositionControl
//! [`MediaControl`]: crate::traits::MediaControl
//! [`ClimateControl`]: crate::traits::ClimateControl
//! [`MockPower`]: crate::mock::MockPower
//! [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
//! [mock backends]: crate::mock
//! [importing the traits]: crate::traits#importing-the-traits

pub mod air_conditioner;
pub mod air_purifier;
pub mod curtain;
pub mod fan;
pub mod heater;
pub mod light;
pub mod switch;
pub mod television;
pub mod thermostat;

pub use air_conditioner::AirConditioner;
pub use air_purifier::AirPurifier;
pub use curtain::Curtain;
pub use fan::Fan;
pub use heater::Heater;
pub use light::Light;
pub use switch::Switch;
pub use television::Television;
pub use thermostat::Thermostat;
