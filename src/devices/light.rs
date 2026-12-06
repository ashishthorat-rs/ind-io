//! The [`Light`] device: built from a power backend and a light backend.
//!
//! The type is re-exported as [`crate::devices::Light`] and as
//! [`crate::Light`].

use crate::error::DeviceError;
use crate::traits::{LightControl, PowerControl, Sealed};

/// A light that combines a power backend and a light backend, and implements
/// [`PowerControl`] and [`LightControl`].
///
/// `P` is the power backend, which holds the power state, and `L` is the light
/// backend, which holds the brightness. [`new`] requires `P` to implement
/// [`PowerControl`] and `L` to implement [`LightControl`], and it takes the
/// power backend first.
///
/// The light adds no behavior of its own. Its [`turn_on`], [`turn_off`] and
/// [`is_on`] pass each call on to the power backend, and its [`set_brightness`]
/// and [`brightness`] pass each call on to the light backend. Each method
/// returns the result from its corresponding backend method. [`toggle`] and
/// [`reset`] are default methods of [`PowerControl`]. The light runs them on
/// its own `is_on`, `turn_on` and `turn_off`, and it does not call a `toggle`
/// or a `reset` of the power backend.
///
/// A brightness is a level of the light capability, not a power state. A
/// brightness of 0 is a level, and a light can be on at it. With the mock
/// backends, every method that changes the power returns `Ok(())`, setting a
/// brightness from 0 to 100 returns `Ok(())` and does not change the power
/// state, and a power change keeps the brightness; see
/// [independent capabilities]. With [`MockLight`], [`set_brightness`] rejects
/// every value above 100 with [`DeviceError::InvalidInput`], and a rejected
/// value leaves the brightness and the power state as they were. The mock
/// backend enforces this limit. The limit has not been checked against a real
/// backend. See [devices] for what the devices have in common.
///
/// # Examples
///
/// With the mock backends, a light accepts every brightness from 0 to 100 with
/// the power off and with the power on, and no brightness changes the power
/// state. Every method that changes the power keeps the brightness, from either
/// power state and with a brightness of 0 and of 70. Each call returns
/// `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockLight, MockPower};
/// use ind_io::traits::{LightControl, PowerControl};
/// use ind_io::{DeviceError, Light};
///
/// type Call = fn(&mut Light<MockPower, MockLight>) -> Result<(), DeviceError>;
///
/// let power_calls: [Call; 4] =
///     [Light::turn_on, Light::turn_off, Light::toggle, Light::reset];
///
/// for on in [false, true] {
///     let mut light = Light::new(MockPower::with_state(on), MockLight::new());
///
///     for percent in 0..=100 {
///         assert_eq!(light.set_brightness(percent), Ok(()));
///         assert_eq!(light.brightness(), percent);
///         assert_eq!(light.is_on(), on);
///     }
/// }
///
/// for call in power_calls {
///     for on in [false, true] {
///         for percent in [0, 70] {
///             let power = MockPower::with_state(on);
///             let mut light = Light::new(power, MockLight::new());
///             light.set_brightness(percent)?;
///
///             assert_eq!(call(&mut light), Ok(()));
///             assert_eq!(light.brightness(), percent);
///         }
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, a light rejects every brightness above 100 with the
/// power off and with the power on. Each call returns
/// [`DeviceError::InvalidInput`], and a rejected value leaves the brightness
/// and the power state as they were:
///
/// ```
/// use ind_io::mock::{MockLight, MockPower};
/// use ind_io::traits::{LightControl, PowerControl};
/// use ind_io::{DeviceError, Light};
///
/// for on in [false, true] {
///     let mut light = Light::new(MockPower::with_state(on), MockLight::new());
///     light.set_brightness(40)?;
///
///     for percent in 101..=u8::MAX {
///         let result = light.set_brightness(percent);
///         assert_eq!(result, Err(DeviceError::InvalidInput));
///         assert_eq!(light.brightness(), 40);
///         assert_eq!(light.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: Light::new
/// [`PowerControl`]: crate::traits::PowerControl
/// [`LightControl`]: crate::traits::LightControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [`set_brightness`]: crate::traits::LightControl::set_brightness
/// [`brightness`]: crate::traits::LightControl::brightness
/// [`MockLight`]: crate::mock::MockLight
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [devices]: crate::devices
#[derive(Debug, Clone)]
pub struct Light<P, L> {
    power: P,
    light: L,
}

impl<P: PowerControl, L: LightControl> Light<P, L> {
    /// Creates a light from a power backend and a light backend.
    ///
    /// The light starts in the state of its backends: `new` does not change
    /// either of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this light is built from a power backend that is
    /// on and a light backend that is at a brightness of 70, and it starts on
    /// at that brightness:
    ///
    /// ```
    /// use ind_io::mock::{MockLight, MockPower};
    /// use ind_io::traits::{LightControl, PowerControl};
    /// use ind_io::Light;
    ///
    /// let mut mock_light = MockLight::new();
    /// mock_light.set_brightness(70)?;
    ///
    /// let light = Light::new(MockPower::with_state(true), mock_light);
    /// assert!(light.is_on());
    /// assert_eq!(light.brightness(), 70);
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    pub fn new(power: P, light: L) -> Self {
        Self { power, light }
    }
}

impl<P, L> Sealed for Light<P, L> {}

impl<P: PowerControl, L> PowerControl for Light<P, L> {
    fn turn_on(&mut self) -> Result<(), DeviceError> {
        self.power.turn_on()
    }

    fn turn_off(&mut self) -> Result<(), DeviceError> {
        self.power.turn_off()
    }

    fn is_on(&self) -> bool {
        self.power.is_on()
    }
}

impl<P, L: LightControl> LightControl for Light<P, L> {
    fn set_brightness(&mut self, percent: u8) -> Result<(), DeviceError> {
        self.light.set_brightness(percent)
    }

    fn brightness(&self) -> u8 {
        self.light.brightness()
    }
}
