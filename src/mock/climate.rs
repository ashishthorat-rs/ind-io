//! The [`MockClimate`] backend: an in-memory target temperature, climate mode
//! and swing mode.
//!
//! The type is re-exported as [`crate::mock::MockClimate`].

use crate::error::DeviceError;
use crate::traits::{ClimateControl, Sealed};
use crate::types::{ClimateMode, SwingMode};

const DEFAULT_TEMPERATURE: f32 = 22.0;

/// A mock backend that holds a target temperature, a climate mode and a swing
/// mode in memory and implements [`ClimateControl`].
///
/// [`new`] creates the backend at a target temperature of 22.0 degrees
/// Celsius, in [`ClimateMode::Auto`] with the swing mode [`SwingMode::Off`],
/// and so does `MockClimate::default()`. The temperature is a target and not a
/// measurement. The backend does not read a sensor, and it does not change the
/// target by itself.
///
/// On this backend, [`set_temperature`] accepts any finite value and imposes
/// no comfort range. It rejects NaN and infinity with
/// [`DeviceError::InvalidInput`] and leaves the temperature as it was. The mock
/// backend enforces this validation rule. The rule has not been checked against
/// a real backend. The backend returns no other error.
///
/// On this backend, [`set_mode`] accepts every [`ClimateMode`], and
/// [`set_swing`] accepts every [`SwingMode`]. The backend stores them and
/// attaches no behavior to either. Setting one of the three values leaves the
/// other two as they were.
///
/// The backend holds no power state. It accepts a target temperature, a
/// climate mode and a swing mode whether the device is on or off. Changing the
/// power state does not change any of the three values it holds; see
/// [independent capabilities]. See [mock backends] for what the mock backends
/// have in common.
///
/// # Examples
///
/// The target temperature starts at 22.0 degrees Celsius. The backend accepts
/// any finite value, and setting the temperature leaves the mode and the swing
/// as they were:
///
/// ```
/// use ind_io::mock::MockClimate;
/// use ind_io::traits::ClimateControl;
/// use ind_io::{ClimateMode, SwingMode};
///
/// let mut backend = MockClimate::new();
/// assert_eq!(backend.temperature(), 22.0);
/// backend.set_mode(ClimateMode::Heat)?;
/// backend.set_swing(SwingMode::Vertical)?;
///
/// let accepted = [7.0, -5.5, 0.0, f32::MIN_POSITIVE, f32::MAX, f32::MIN];
/// for celsius in accepted {
///     backend.set_temperature(celsius)?;
///     assert_eq!(backend.temperature(), celsius);
///     assert_eq!(backend.mode(), ClimateMode::Heat);
///     assert_eq!(backend.swing(), SwingMode::Vertical);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// The backend rejects NaN and infinity. A rejected value leaves the
/// temperature as it was:
///
/// ```
/// use ind_io::mock::MockClimate;
/// use ind_io::traits::ClimateControl;
/// use ind_io::DeviceError;
///
/// let mut backend = MockClimate::new();
/// backend.set_temperature(21.0)?;
/// for celsius in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
///     let result = backend.set_temperature(celsius);
///     assert_eq!(result, Err(DeviceError::InvalidInput));
///     assert_eq!(backend.temperature(), 21.0);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// The backend stores every mode and every swing mode. Setting a mode leaves
/// the temperature and the swing as they were, and setting a swing leaves the
/// temperature and the mode as they were:
///
/// ```
/// use ind_io::mock::MockClimate;
/// use ind_io::traits::ClimateControl;
/// use ind_io::{ClimateMode, SwingMode};
///
/// let mut backend = MockClimate::new();
/// backend.set_temperature(21.0)?;
/// backend.set_swing(SwingMode::Both)?;
///
/// for mode in [
///     ClimateMode::Cool,
///     ClimateMode::Heat,
///     ClimateMode::Dry,
///     ClimateMode::Auto,
///     ClimateMode::Fan,
/// ] {
///     backend.set_mode(mode)?;
///     assert_eq!(backend.mode(), mode);
///     assert_eq!(backend.temperature(), 21.0);
///     assert_eq!(backend.swing(), SwingMode::Both);
/// }
///
/// for swing in [
///     SwingMode::Vertical,
///     SwingMode::Horizontal,
///     SwingMode::Off,
///     SwingMode::Both,
/// ] {
///     backend.set_swing(swing)?;
///     assert_eq!(backend.swing(), swing);
///     assert_eq!(backend.temperature(), 21.0);
///     assert_eq!(backend.mode(), ClimateMode::Fan);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// A [`Thermostat`] that is built from the backend accepts a target
/// temperature, a climate mode and a swing mode with the power off and with
/// the power on, and none of them changes the power state. Turning the power on
/// or off keeps all three:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower};
/// use ind_io::traits::{ClimateControl, PowerControl};
/// use ind_io::{ClimateMode, SwingMode, Thermostat};
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut thermostat = Thermostat::new(power, MockClimate::new());
///
///     thermostat.set_temperature(24.5)?;
///     thermostat.set_mode(ClimateMode::Heat)?;
///     thermostat.set_swing(SwingMode::Vertical)?;
///     assert_eq!(thermostat.is_on(), on);
///
///     thermostat.turn_on()?;
///     assert_eq!(thermostat.temperature(), 24.5);
///     assert_eq!(thermostat.mode(), ClimateMode::Heat);
///     assert_eq!(thermostat.swing(), SwingMode::Vertical);
///
///     thermostat.turn_off()?;
///     assert_eq!(thermostat.temperature(), 24.5);
///     assert_eq!(thermostat.mode(), ClimateMode::Heat);
///     assert_eq!(thermostat.swing(), SwingMode::Vertical);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: MockClimate::new
/// [`set_temperature`]: crate::traits::ClimateControl::set_temperature
/// [`set_mode`]: crate::traits::ClimateControl::set_mode
/// [`set_swing`]: crate::traits::ClimateControl::set_swing
/// [`ClimateControl`]: crate::traits::ClimateControl
/// [`ClimateMode`]: crate::ClimateMode
/// [`ClimateMode::Auto`]: crate::ClimateMode::Auto
/// [`SwingMode`]: crate::SwingMode
/// [`SwingMode::Off`]: crate::SwingMode::Off
/// [`Thermostat`]: crate::Thermostat
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [mock backends]: crate::mock
#[derive(Debug, Clone)]
pub struct MockClimate {
    temperature: f32,
    mode: ClimateMode,
    swing: SwingMode,
}

impl MockClimate {
    /// Creates a climate backend with a target temperature of 22.0 degrees
    /// Celsius, the mode `Auto` and the swing mode `Off`.
    ///
    /// `MockClimate::default()` creates the same backend.
    ///
    /// # Examples
    ///
    /// ```
    /// use ind_io::mock::MockClimate;
    /// use ind_io::traits::ClimateControl;
    /// use ind_io::{ClimateMode, SwingMode};
    ///
    /// for backend in [MockClimate::new(), MockClimate::default()] {
    ///     assert_eq!(backend.temperature(), 22.0);
    ///     assert_eq!(backend.mode(), ClimateMode::Auto);
    ///     assert_eq!(backend.swing(), SwingMode::Off);
    /// }
    /// ```
    pub fn new() -> Self {
        Self {
            temperature: DEFAULT_TEMPERATURE,
            mode: ClimateMode::Auto,
            swing: SwingMode::Off,
        }
    }
}

impl Default for MockClimate {
    fn default() -> Self {
        Self::new()
    }
}

impl Sealed for MockClimate {}

impl ClimateControl for MockClimate {
    fn set_temperature(&mut self, celsius: f32) -> Result<(), DeviceError> {
        if !celsius.is_finite() {
            return Err(DeviceError::InvalidInput);
        }

        self.temperature = celsius;
        Ok(())
    }

    fn set_mode(&mut self, mode: ClimateMode) -> Result<(), DeviceError> {
        self.mode = mode;
        Ok(())
    }

    fn set_swing(&mut self, swing: SwingMode) -> Result<(), DeviceError> {
        self.swing = swing;
        Ok(())
    }

    fn temperature(&self) -> f32 {
        self.temperature
    }

    fn mode(&self) -> ClimateMode {
        self.mode
    }

    fn swing(&self) -> SwingMode {
        self.swing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_22_celcius_in_auto_mode_with_swing_off() {
        let mock = MockClimate::new();
        assert_eq!(mock.temperature(), 22.0);
        assert_eq!(mock.mode(), ClimateMode::Auto);
        assert_eq!(mock.swing(), SwingMode::Off);
    }

    #[test]
    fn set_temperature_accepts_any_finite_value() {
        let mut mock = MockClimate::new();
        mock.set_temperature(7.0).unwrap();
        assert_eq!(mock.temperature(), 7.0);
        mock.set_temperature(-5.5).unwrap();
        assert_eq!(mock.temperature(), -5.5);
    }

    #[test]
    fn set_temperature_rejects_non_finite_values() {
        let mut mock = MockClimate::new();
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(mock.set_temperature(value), Err(DeviceError::InvalidInput));
            assert_eq!(mock.temperature(), 22.0);
        }
    }

    #[test]
    fn set_mode_updates_state() {
        let mut mock = MockClimate::new();
        for mode in [
            ClimateMode::Cool,
            ClimateMode::Heat,
            ClimateMode::Fan,
            ClimateMode::Dry,
            ClimateMode::Auto,
        ] {
            mock.set_mode(mode).unwrap();
            assert_eq!(mock.mode(), mode);
        }
    }

    #[test]
    fn set_swing_updates_state() {
        let mut mock = MockClimate::new();
        for swing in [
            SwingMode::Vertical,
            SwingMode::Horizontal,
            SwingMode::Both,
            SwingMode::Off,
        ] {
            mock.set_swing(swing).unwrap();
            assert_eq!(mock.swing(), swing);
        }
    }
}
