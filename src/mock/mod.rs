//! In-memory mock backends for the capability traits.
//!
//! A backend implements a capability trait, and a device combines backends.
//! Each mock backend stores its state in memory. This crate does not provide
//! backends for real hardware. The crate is `no_std`, and the mock backends
//! use only `core`.
//!
//! `new` creates each mock backend in the state given here:
//!
//! * [`MockPower`] implements [`PowerControl`] and starts off;
//! * [`MockSpeed`] implements [`SpeedControl`] and starts at [`Speed::Off`];
//! * [`MockLight`] implements [`LightControl`] and starts at a brightness of
//!   0;
//! * [`MockPosition`] implements [`PositionControl`] and starts at a position
//!   of 0, which is closed;
//! * [`MockMedia`] implements [`MediaControl`] and starts at channel 1, at a
//!   volume of 0 and not muted;
//! * [`MockClimate`] implements [`ClimateControl`] and starts at a target
//!   temperature of 22.0 degrees Celsius, in [`ClimateMode::Auto`] with the
//!   swing mode [`SwingMode::Off`].
//!
//! ```
//! use ind_io::mock::{
//!     MockClimate, MockLight, MockMedia, MockPosition, MockPower, MockSpeed,
//! };
//! use ind_io::traits::{
//!     ClimateControl, LightControl, MediaControl, PositionControl,
//!     PowerControl, SpeedControl,
//! };
//! use ind_io::{ClimateMode, Speed, SwingMode};
//!
//! assert!(!MockPower::new().is_on());
//! assert_eq!(MockSpeed::new().speed(), Speed::Off);
//! assert_eq!(MockLight::new().brightness(), 0);
//!
//! let position = MockPosition::new();
//! assert_eq!(position.position(), 0);
//! assert!(position.is_closed());
//!
//! let media = MockMedia::new();
//! assert_eq!(media.channel(), 1);
//! assert_eq!(media.volume(), 0);
//! assert!(!media.is_muted());
//!
//! let climate = MockClimate::new();
//! assert_eq!(climate.temperature(), 22.0);
//! assert_eq!(climate.mode(), ClimateMode::Auto);
//! assert_eq!(climate.swing(), SwingMode::Off);
//! ```
//!
//! Each mock backend is defined in a submodule of its own, such as
//! `mock::power`, and re-exported here. Both paths name the same type. The
//! mock backends are not re-exported at the crate root, so import them from
//! this module, as in `use ind_io::mock::MockPower;`.
//!
//! # Using mock backends
//!
//! A device takes one backend for each capability that it combines. Code that
//! is generic over a capability trait runs on a device built from mock
//! backends, so a test of that code needs no hardware:
//!
//! ```
//! use ind_io::mock::{MockLight, MockPower};
//! use ind_io::traits::{LightControl, PowerControl};
//! use ind_io::{DeviceError, Light};
//!
//! fn night_light<D>(device: &mut D) -> Result<(), DeviceError>
//! where
//!     D: LightControl + PowerControl,
//! {
//!     device.set_brightness(10)?;
//!     device.turn_on()
//! }
//!
//! let mut light = Light::new(MockPower::new(), MockLight::new());
//! night_light(&mut light)?;
//! assert!(light.is_on());
//! assert_eq!(light.brightness(), 10);
//! # Ok::<(), ind_io::DeviceError>(())
//! ```
//!
//! A mock backend implements its capability trait, so a test can exercise
//! the capability directly without constructing a device.
//!
//! # Settings and power
//!
//! A device holds its power state in its power backend, such as [`MockPower`].
//! Every other mock backend, such as [`MockLight`], holds the values of its own
//! capability and no power state. It accepts a valid value whether the device
//! is on or off. Changing the power state does not change the values it
//! holds. For every capability other than power, the examples in the
//! [independent capabilities] section of the [`traits`] page show that a valid
//! value is accepted with the power off and with the power on, and that the
//! value is kept when the power is turned off, on and off again. Whether
//! hardware can keep the values that were set when the power changes has not
//! been validated.
//!
//! The example builds a [`Light`] twice, once with the power off and once with
//! the power on. Each time, it sets a brightness and checks that the power
//! state did not change. It then turns the power on and off, and checks the
//! brightness after each change:
//!
//! ```
//! use ind_io::mock::{MockLight, MockPower};
//! use ind_io::traits::{LightControl, PowerControl};
//! use ind_io::Light;
//!
//! for on in [false, true] {
//!     let mut light = Light::new(MockPower::with_state(on), MockLight::new());
//!
//!     light.set_brightness(70)?;
//!     assert_eq!(light.is_on(), on);
//!     assert_eq!(light.brightness(), 70);
//!
//!     light.turn_on()?;
//!     assert_eq!(light.brightness(), 70);
//!
//!     light.turn_off()?;
//!     assert_eq!(light.brightness(), 70);
//! }
//! # Ok::<(), ind_io::DeviceError>(())
//! ```
//!
//! # Errors
//!
//! Mock backends return [`DeviceError::InvalidInput`] when a value breaks a
//! validation rule of their respective capabilities. A rejected call leaves the
//! backend's previously held value unchanged. Four mock backends have such
//! rules:
//!
//! * [`MockLight`] rejects a brightness above 100;
//! * [`MockPosition`] rejects a position above 100;
//! * [`MockMedia`] rejects a channel of 0 and a volume above 100;
//! * [`MockClimate`] rejects a target temperature that is NaN or infinite.
//!
//! [`MockPower`] and [`MockSpeed`] have no such rules and return no error. The
//! mock backends enforce the rules above. The rules have not been checked
//! against a real backend.
//!
//! The example sets a value, runs the rejected values, and checks that the
//! value is the same afterwards:
//!
//! ```
//! use ind_io::mock::{MockClimate, MockLight, MockMedia, MockPosition};
//! use ind_io::traits::{
//!     ClimateControl, LightControl, MediaControl, PositionControl,
//! };
//! use ind_io::DeviceError;
//!
//! let mut mock_light = MockLight::new();
//! mock_light.set_brightness(40)?;
//! for percent in 101..=u8::MAX {
//!     let result = mock_light.set_brightness(percent);
//!     assert_eq!(result, Err(DeviceError::InvalidInput));
//! }
//! assert_eq!(mock_light.brightness(), 40);
//!
//! let mut mock_position = MockPosition::new();
//! mock_position.set_position(40)?;
//! for percent in 101..=u8::MAX {
//!     let result = mock_position.set_position(percent);
//!     assert_eq!(result, Err(DeviceError::InvalidInput));
//! }
//! assert_eq!(mock_position.position(), 40);
//!
//! let mut mock_media = MockMedia::new();
//! mock_media.set_channel(5)?;
//! let result = mock_media.set_channel(0);
//! assert_eq!(result, Err(DeviceError::InvalidInput));
//! assert_eq!(mock_media.channel(), 5);
//!
//! mock_media.set_volume(40)?;
//! for volume in 101..=u8::MAX {
//!     let result = mock_media.set_volume(volume);
//!     assert_eq!(result, Err(DeviceError::InvalidInput));
//! }
//! assert_eq!(mock_media.volume(), 40);
//!
//! let mut mock_climate = MockClimate::new();
//! mock_climate.set_temperature(21.0)?;
//! for celsius in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
//!     let result = mock_climate.set_temperature(celsius);
//!     assert_eq!(result, Err(DeviceError::InvalidInput));
//! }
//! assert_eq!(mock_climate.temperature(), 21.0);
//! # Ok::<(), ind_io::DeviceError>(())
//! ```
//!
//! The variants `HardwareFailure`, `NotSupported` and `Timeout` are
//! [provisional]: no type in this crate returns them. Mock backends cannot
//! be configured to return these errors on request. Because the traits are
//! [sealed], code outside this crate cannot implement its own backend.
//! Consequently, tests outside this crate cannot make a backend return these
//! variants.
//!
//! [`PowerControl`]: crate::traits::PowerControl
//! [`SpeedControl`]: crate::traits::SpeedControl
//! [`LightControl`]: crate::traits::LightControl
//! [`PositionControl`]: crate::traits::PositionControl
//! [`MediaControl`]: crate::traits::MediaControl
//! [`ClimateControl`]: crate::traits::ClimateControl
//! [`Light`]: crate::Light
//! [`Speed::Off`]: crate::Speed::Off
//! [`ClimateMode::Auto`]: crate::ClimateMode::Auto
//! [`SwingMode::Off`]: crate::SwingMode::Off
//! [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
//! [provisional]: crate::DeviceError#provisional-variants
//! [`traits`]: crate::traits
//! [independent capabilities]: crate::traits#independent-capabilities
//! [sealed]: crate::traits#sealed-traits

pub mod climate;
pub mod light;
pub mod media;
pub mod position;
pub mod power;
pub mod speed;

pub use climate::MockClimate;
pub use light::MockLight;
pub use media::MockMedia;
pub use position::MockPosition;
pub use power::MockPower;
pub use speed::MockSpeed;
