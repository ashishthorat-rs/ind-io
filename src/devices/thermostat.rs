//! The [`Thermostat`] device: built from a power backend and a climate backend.
//!
//! The type is re-exported as [`crate::devices::Thermostat`] and as
//! [`crate::Thermostat`].

use crate::error::DeviceError;
use crate::traits::{ClimateControl, PowerControl, Sealed};
use crate::types::{ClimateMode, SwingMode};

/// A thermostat that combines a power backend and a climate backend, and
/// implements [`PowerControl`] and [`ClimateControl`].
///
/// `P` is the power backend, which holds the power state, and `C` is the
/// climate backend, which holds the target temperature, the climate mode and
/// the swing mode. [`new`] requires `P` to implement [`PowerControl`] and `C`
/// to implement [`ClimateControl`], and it takes the power backend first. A
/// thermostat has the same backends and implements the same traits as a
/// [`Heater`].
///
/// The thermostat adds no behavior of its own. Its [`turn_on`], [`turn_off`]
/// and [`is_on`] pass each call on to the power backend, and its
/// [`ClimateControl`] methods pass each call on to the climate backend. Each
/// method returns the result from its corresponding backend method. [`toggle`]
/// and [`reset`] are default methods of [`PowerControl`]. The thermostat runs
/// them on its own `is_on`, `turn_on` and `turn_off`, and it does not call a
/// `toggle` or a `reset` of the power backend.
///
/// The thermostat does not restrict the climate mode. It passes every
/// [`ClimateMode`] on to the climate backend, so a thermostat whose climate
/// backend is [`MockClimate`] accepts [`ClimateMode::Cool`]. The crate attaches
/// no behavior to a mode or a swing mode: a backend decides what each does, and
/// whether the backend offers it.
///
/// The target temperature, the mode and the swing mode are levels of the
/// climate capability, not power states. With the mock backends, every method
/// that changes the power returns `Ok(())` and keeps all three, and each setter
/// changes only its own value and keeps the power state; see
/// [independent capabilities].
///
/// The temperature of a thermostat is the configured target and not a
/// measurement: [`temperature`] returns the target that the climate backend
/// holds. This crate does not read sensors and has no control strategy. Code
/// that reacts to a room temperature, such as the controller in the
/// `advanced_thermostat` example, is application code, and the application
/// supplies that temperature. The example uses a simulated room temperature.
///
/// The thermostat sets no limit on the target temperature. An application that
/// needs a limit applies it before it calls [`set_temperature`].
///
/// With [`MockClimate`], [`set_temperature`] accepts targets below 0 and above
/// 30, such as -5.5 and 45.0, and rejects NaN and infinity with
/// [`DeviceError::InvalidInput`]. A rejected value leaves the temperature, the
/// mode, the swing mode and the power state as they were. The mock backend
/// enforces this validation rule. The rule has not been checked against a real
/// backend. See [devices] for what the devices have in common.
///
/// # Examples
///
/// With the mock backends, a thermostat accepts every climate mode, every swing
/// mode and the targets that the example lists, with the power off and with the
/// power on. Each setter changes only its own value and keeps the power state.
/// Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower};
/// use ind_io::traits::{ClimateControl, PowerControl};
/// use ind_io::{ClimateMode, SwingMode, Thermostat};
///
/// let modes = [
///     ClimateMode::Cool,
///     ClimateMode::Heat,
///     ClimateMode::Dry,
///     ClimateMode::Fan,
///     ClimateMode::Auto,
/// ];
/// let swings = [
///     SwingMode::Off,
///     SwingMode::Vertical,
///     SwingMode::Horizontal,
///     SwingMode::Both,
/// ];
/// let targets = [-5.5, 0.0, 21.0, 30.5, 45.0];
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut thermostat = Thermostat::new(power, MockClimate::new());
///     thermostat.set_temperature(21.0)?;
///     thermostat.set_mode(ClimateMode::Heat)?;
///     thermostat.set_swing(SwingMode::Both)?;
///
///     for mode in modes {
///         assert_eq!(thermostat.set_mode(mode), Ok(()));
///         assert_eq!(thermostat.mode(), mode);
///         assert_eq!(thermostat.temperature(), 21.0);
///         assert_eq!(thermostat.swing(), SwingMode::Both);
///         assert_eq!(thermostat.is_on(), on);
///     }
///
///     thermostat.set_mode(ClimateMode::Dry)?;
///     for swing in swings {
///         assert_eq!(thermostat.set_swing(swing), Ok(()));
///         assert_eq!(thermostat.swing(), swing);
///         assert_eq!(thermostat.temperature(), 21.0);
///         assert_eq!(thermostat.mode(), ClimateMode::Dry);
///         assert_eq!(thermostat.is_on(), on);
///     }
///
///     thermostat.set_swing(SwingMode::Both)?;
///     for celsius in targets {
///         assert_eq!(thermostat.set_temperature(celsius), Ok(()));
///         assert_eq!(thermostat.temperature(), celsius);
///         assert_eq!(thermostat.mode(), ClimateMode::Dry);
///         assert_eq!(thermostat.swing(), SwingMode::Both);
///         assert_eq!(thermostat.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, every method that changes the power keeps the target
/// temperature, the mode and the swing mode of a thermostat, from either power
/// state. Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower};
/// use ind_io::traits::{ClimateControl, PowerControl};
/// use ind_io::{ClimateMode, DeviceError, SwingMode, Thermostat};
///
/// type Call =
///     fn(&mut Thermostat<MockPower, MockClimate>) -> Result<(), DeviceError>;
///
/// let power_calls: [Call; 4] = [
///     Thermostat::turn_on,
///     Thermostat::turn_off,
///     Thermostat::toggle,
///     Thermostat::reset,
/// ];
///
/// for call in power_calls {
///     for on in [false, true] {
///         let power = MockPower::with_state(on);
///         let mut thermostat = Thermostat::new(power, MockClimate::new());
///         thermostat.set_temperature(24.0)?;
///         thermostat.set_mode(ClimateMode::Dry)?;
///         thermostat.set_swing(SwingMode::Vertical)?;
///
///         assert_eq!(call(&mut thermostat), Ok(()));
///         assert_eq!(thermostat.temperature(), 24.0);
///         assert_eq!(thermostat.mode(), ClimateMode::Dry);
///         assert_eq!(thermostat.swing(), SwingMode::Vertical);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, a thermostat rejects NaN and infinity as a target
/// temperature, with the power off and with the power on. Each call returns
/// [`DeviceError::InvalidInput`], and a rejected value leaves the temperature,
/// the mode, the swing mode and the power state as they were:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower};
/// use ind_io::traits::{ClimateControl, PowerControl};
/// use ind_io::{ClimateMode, DeviceError, SwingMode, Thermostat};
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut thermostat = Thermostat::new(power, MockClimate::new());
///     thermostat.set_temperature(21.0)?;
///     thermostat.set_mode(ClimateMode::Dry)?;
///     thermostat.set_swing(SwingMode::Both)?;
///
///     for celsius in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
///         let result = thermostat.set_temperature(celsius);
///         assert_eq!(result, Err(DeviceError::InvalidInput));
///         assert_eq!(thermostat.temperature(), 21.0);
///         assert_eq!(thermostat.mode(), ClimateMode::Dry);
///         assert_eq!(thermostat.swing(), SwingMode::Both);
///         assert_eq!(thermostat.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: Thermostat::new
/// [`Heater`]: crate::Heater
/// [`PowerControl`]: crate::traits::PowerControl
/// [`ClimateControl`]: crate::traits::ClimateControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [`set_temperature`]: crate::traits::ClimateControl::set_temperature
/// [`temperature`]: crate::traits::ClimateControl::temperature
/// [`ClimateMode`]: crate::ClimateMode
/// [`ClimateMode::Cool`]: crate::ClimateMode::Cool
/// [`MockClimate`]: crate::mock::MockClimate
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [devices]: crate::devices
#[derive(Debug, Clone)]
pub struct Thermostat<P, C> {
    power: P,
    climate: C,
}

impl<P: PowerControl, C: ClimateControl> Thermostat<P, C> {
    /// Creates a thermostat from a power backend and a climate backend.
    ///
    /// The thermostat starts in the state of its backends: `new` does not
    /// change either of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this thermostat is built from a power backend
    /// that is on and a climate backend that is at a target of 24.0 degrees
    /// Celsius, in the mode [`ClimateMode::Dry`] with the swing mode
    /// [`SwingMode::Vertical`], and it starts on in that state:
    ///
    /// ```
    /// use ind_io::mock::{MockClimate, MockPower};
    /// use ind_io::traits::{ClimateControl, PowerControl};
    /// use ind_io::{ClimateMode, SwingMode, Thermostat};
    ///
    /// let mut mock_climate = MockClimate::new();
    /// mock_climate.set_temperature(24.0)?;
    /// mock_climate.set_mode(ClimateMode::Dry)?;
    /// mock_climate.set_swing(SwingMode::Vertical)?;
    ///
    /// let thermostat =
    ///     Thermostat::new(MockPower::with_state(true), mock_climate);
    /// assert!(thermostat.is_on());
    /// assert_eq!(thermostat.temperature(), 24.0);
    /// assert_eq!(thermostat.mode(), ClimateMode::Dry);
    /// assert_eq!(thermostat.swing(), SwingMode::Vertical);
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    ///
    /// [`ClimateMode::Dry`]: crate::ClimateMode::Dry
    /// [`SwingMode::Vertical`]: crate::SwingMode::Vertical
    pub fn new(power: P, climate: C) -> Self {
        Self { power, climate }
    }
}

impl<P, C> Sealed for Thermostat<P, C> {}

impl<P: PowerControl, C> PowerControl for Thermostat<P, C> {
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

impl<P, C: ClimateControl> ClimateControl for Thermostat<P, C> {
    fn set_temperature(&mut self, celsius: f32) -> Result<(), DeviceError> {
        self.climate.set_temperature(celsius)
    }

    fn set_mode(&mut self, mode: ClimateMode) -> Result<(), DeviceError> {
        self.climate.set_mode(mode)
    }

    fn set_swing(&mut self, swing: SwingMode) -> Result<(), DeviceError> {
        self.climate.set_swing(swing)
    }

    fn temperature(&self) -> f32 {
        self.climate.temperature()
    }

    fn mode(&self) -> ClimateMode {
        self.climate.mode()
    }

    fn swing(&self) -> SwingMode {
        self.climate.swing()
    }
}
