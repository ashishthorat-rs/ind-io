//! The [`MockLight`] backend: an in-memory brightness.
//!
//! The type is re-exported as [`crate::mock::MockLight`].

use crate::error::DeviceError;
use crate::traits::{LightControl, Sealed};
use crate::types::MAX_PERCENT;

/// A mock backend that holds a brightness in memory and implements
/// [`LightControl`].
///
/// The brightness is a percentage from 0 to 100. [`new`] creates the backend
/// at a brightness of 0, and so does `MockLight::default()`. A brightness of 0
/// is a level of this capability, not a power state.
///
/// On this backend, [`set_brightness`] accepts every value from 0 to 100. It
/// rejects every value above 100 with [`DeviceError::InvalidInput`] and leaves
/// the brightness as it was. The mock backend enforces this limit. The limit
/// has not been checked against a real backend. The backend returns no other
/// error.
///
/// The backend holds the brightness and no power state. It accepts a
/// brightness whether the device is on or off. Changing the power state does
/// not change the brightness it holds; see [independent capabilities]. See
/// [mock backends] for what the mock backends have in common.
///
/// # Examples
///
/// The backend starts at a brightness of 0. It accepts every value from 0 to
/// 100 and rejects every value above 100. A rejected value leaves the
/// brightness as it was:
///
/// ```
/// use ind_io::mock::MockLight;
/// use ind_io::traits::LightControl;
/// use ind_io::DeviceError;
///
/// let mut backend = MockLight::new();
/// assert_eq!(backend.brightness(), 0);
///
/// for percent in 0..=100 {
///     backend.set_brightness(percent)?;
///     assert_eq!(backend.brightness(), percent);
/// }
///
/// backend.set_brightness(40)?;
/// for percent in 101..=u8::MAX {
///     let result = backend.set_brightness(percent);
///     assert_eq!(result, Err(DeviceError::InvalidInput));
///     assert_eq!(backend.brightness(), 40);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// A [`Light`] that is built from the backend accepts every brightness with
/// the power off and with the power on, and no brightness changes the power
/// state. Turning the power on or off keeps the brightness:
///
/// ```
/// use ind_io::mock::{MockLight, MockPower};
/// use ind_io::traits::{LightControl, PowerControl};
/// use ind_io::Light;
///
/// for on in [false, true] {
///     let mut light = Light::new(MockPower::with_state(on), MockLight::new());
///
///     for percent in 0..=100 {
///         light.set_brightness(percent)?;
///         assert_eq!(light.brightness(), percent);
///         assert_eq!(light.is_on(), on);
///     }
///
///     light.set_brightness(70)?;
///     light.turn_on()?;
///     assert_eq!(light.brightness(), 70);
///     light.turn_off()?;
///     assert_eq!(light.brightness(), 70);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: MockLight::new
/// [`Light`]: crate::Light
/// [`set_brightness`]: crate::traits::LightControl::set_brightness
/// [`LightControl`]: crate::traits::LightControl
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [mock backends]: crate::mock
#[derive(Debug, Clone)]
pub struct MockLight {
    brightness: u8,
}

impl MockLight {
    /// Creates a light backend at a brightness of 0.
    ///
    /// `MockLight::default()` creates the same backend.
    ///
    /// # Examples
    ///
    /// ```
    /// use ind_io::mock::MockLight;
    /// use ind_io::traits::LightControl;
    ///
    /// assert_eq!(MockLight::new().brightness(), 0);
    /// assert_eq!(MockLight::default().brightness(), 0);
    /// ```
    pub fn new() -> Self {
        Self { brightness: 0 }
    }
}

impl Default for MockLight {
    fn default() -> Self {
        Self::new()
    }
}

impl Sealed for MockLight {}

impl LightControl for MockLight {
    fn set_brightness(&mut self, percent: u8) -> Result<(), DeviceError> {
        if percent > MAX_PERCENT {
            return Err(DeviceError::InvalidInput);
        }

        self.brightness = percent;
        Ok(())
    }

    fn brightness(&self) -> u8 {
        self.brightness
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_zero_brightness() {
        assert_eq!(MockLight::new().brightness, 0);
    }

    #[test]
    fn set_brightness_updates_state() {
        let mut mock = MockLight::new();
        for percent in [50, 100, 0] {
            mock.set_brightness(percent).unwrap();
            assert_eq!(mock.brightness(), percent);
        }
    }

    #[test]
    fn set_brightness_rejects_values_above_100() {
        let mut mock = MockLight::new();
        mock.set_brightness(40).unwrap();
        assert_eq!(mock.set_brightness(101), Err(DeviceError::InvalidInput));
        assert_eq!(mock.set_brightness(255), Err(DeviceError::InvalidInput));
        assert_eq!(mock.brightness(), 40);
    }
}
