//! The [`Heater`] device: built from a power backend and a climate backend.
//!
//! The type is re-exported as [`crate::devices::Heater`] and as
//! [`crate::Heater`].

use crate::error::DeviceError;
use crate::traits::{ClimateControl, PowerControl, Sealed};
use crate::types::{ClimateMode, SwingMode};

/// A heater that combines a power backend and a climate backend, and implements
/// [`PowerControl`] and [`ClimateControl`].
///
/// `P` is the power backend, which holds the power state, and `C` is the
/// climate backend, which holds the target temperature, the climate mode and
/// the swing mode. [`new`] requires `P` to implement [`PowerControl`] and `C`
/// to implement [`ClimateControl`], and it takes the power backend first. A
/// heater has the same backends and implements the same traits as a
/// [`Thermostat`].
///
/// The heater adds no behavior of its own. Its [`turn_on`], [`turn_off`] and
/// [`is_on`] pass each call on to the power backend, and its [`ClimateControl`]
/// methods pass each call on to the climate backend. Each method returns the
/// result from its corresponding backend method. [`toggle`] and [`reset`] are
/// default methods of [`PowerControl`]. The heater runs them on its own
/// `is_on`, `turn_on` and `turn_off`, and it does not call a `toggle` or a
/// `reset` of the power backend.
///
/// The heater does not restrict the climate mode. It passes every
/// [`ClimateMode`] on to the climate backend, so a heater whose climate backend
/// is [`MockClimate`] accepts [`ClimateMode::Cool`]. The crate attaches no
/// behavior to a mode or a swing mode: a backend decides what each does, and
/// whether the backend offers it.
///
/// The target temperature, the mode and the swing mode are levels of the
/// climate capability, not power states. With the mock backends, every method
/// that changes the power returns `Ok(())` and keeps all three, and each setter
/// changes only its own value and keeps the power state; see
/// [independent capabilities].
///
/// The temperature of a heater is the configured target and not a measurement:
/// [`temperature`] returns the target that the climate backend holds. This
/// crate does not read sensors and has no control strategy.
///
/// The heater sets no limit on the target temperature. An application that
/// needs a limit applies it before it calls [`set_temperature`]. The
/// `advanced_heater` example applies an upper limit of 30 degrees Celsius
/// before it sets a target. That limit is illustrative application policy, not
/// a recommended safety standard or a hardware safety guarantee.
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
/// With the mock backends, a heater accepts every climate mode, every swing
/// mode and the targets that the example lists, with the power off and with the
/// power on. Each setter changes only its own value and keeps the power state.
/// Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower};
/// use ind_io::traits::{ClimateControl, PowerControl};
/// use ind_io::{ClimateMode, Heater, SwingMode};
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
///     let mut heater = Heater::new(power, MockClimate::new());
///     heater.set_temperature(21.0)?;
///     heater.set_mode(ClimateMode::Heat)?;
///     heater.set_swing(SwingMode::Both)?;
///
///     for mode in modes {
///         assert_eq!(heater.set_mode(mode), Ok(()));
///         assert_eq!(heater.mode(), mode);
///         assert_eq!(heater.temperature(), 21.0);
///         assert_eq!(heater.swing(), SwingMode::Both);
///         assert_eq!(heater.is_on(), on);
///     }
///
///     heater.set_mode(ClimateMode::Dry)?;
///     for swing in swings {
///         assert_eq!(heater.set_swing(swing), Ok(()));
///         assert_eq!(heater.swing(), swing);
///         assert_eq!(heater.temperature(), 21.0);
///         assert_eq!(heater.mode(), ClimateMode::Dry);
///         assert_eq!(heater.is_on(), on);
///     }
///
///     heater.set_swing(SwingMode::Both)?;
///     for celsius in targets {
///         assert_eq!(heater.set_temperature(celsius), Ok(()));
///         assert_eq!(heater.temperature(), celsius);
///         assert_eq!(heater.mode(), ClimateMode::Dry);
///         assert_eq!(heater.swing(), SwingMode::Both);
///         assert_eq!(heater.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, every method that changes the power keeps the target
/// temperature, the mode and the swing mode of a heater, from either power
/// state. Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower};
/// use ind_io::traits::{ClimateControl, PowerControl};
/// use ind_io::{ClimateMode, DeviceError, Heater, SwingMode};
///
/// type Call =
///     fn(&mut Heater<MockPower, MockClimate>) -> Result<(), DeviceError>;
///
/// let power_calls: [Call; 4] = [
///     Heater::turn_on,
///     Heater::turn_off,
///     Heater::toggle,
///     Heater::reset,
/// ];
///
/// for call in power_calls {
///     for on in [false, true] {
///         let power = MockPower::with_state(on);
///         let mut heater = Heater::new(power, MockClimate::new());
///         heater.set_temperature(24.0)?;
///         heater.set_mode(ClimateMode::Dry)?;
///         heater.set_swing(SwingMode::Vertical)?;
///
///         assert_eq!(call(&mut heater), Ok(()));
///         assert_eq!(heater.temperature(), 24.0);
///         assert_eq!(heater.mode(), ClimateMode::Dry);
///         assert_eq!(heater.swing(), SwingMode::Vertical);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, a heater rejects NaN and infinity as a target
/// temperature, with the power off and with the power on. Each call returns
/// [`DeviceError::InvalidInput`], and a rejected value leaves the temperature,
/// the mode, the swing mode and the power state as they were:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower};
/// use ind_io::traits::{ClimateControl, PowerControl};
/// use ind_io::{ClimateMode, DeviceError, Heater, SwingMode};
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut heater = Heater::new(power, MockClimate::new());
///     heater.set_temperature(21.0)?;
///     heater.set_mode(ClimateMode::Dry)?;
///     heater.set_swing(SwingMode::Both)?;
///
///     for celsius in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
///         let result = heater.set_temperature(celsius);
///         assert_eq!(result, Err(DeviceError::InvalidInput));
///         assert_eq!(heater.temperature(), 21.0);
///         assert_eq!(heater.mode(), ClimateMode::Dry);
///         assert_eq!(heater.swing(), SwingMode::Both);
///         assert_eq!(heater.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: Heater::new
/// [`Thermostat`]: crate::Thermostat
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
pub struct Heater<P, C> {
    power: P,
    climate: C,
}

impl<P: PowerControl, C: ClimateControl> Heater<P, C> {
    /// Creates a heater from a power backend and a climate backend.
    ///
    /// The heater starts in the state of its backends: `new` does not change
    /// either of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this heater is built from a power backend that
    /// is on and a climate backend that is at a target of 24.0 degrees Celsius,
    /// in the mode [`ClimateMode::Dry`] with the swing mode
    /// [`SwingMode::Vertical`], and it starts on in that state:
    ///
    /// ```
    /// use ind_io::mock::{MockClimate, MockPower};
    /// use ind_io::traits::{ClimateControl, PowerControl};
    /// use ind_io::{ClimateMode, Heater, SwingMode};
    ///
    /// let mut mock_climate = MockClimate::new();
    /// mock_climate.set_temperature(24.0)?;
    /// mock_climate.set_mode(ClimateMode::Dry)?;
    /// mock_climate.set_swing(SwingMode::Vertical)?;
    ///
    /// let heater = Heater::new(MockPower::with_state(true), mock_climate);
    /// assert!(heater.is_on());
    /// assert_eq!(heater.temperature(), 24.0);
    /// assert_eq!(heater.mode(), ClimateMode::Dry);
    /// assert_eq!(heater.swing(), SwingMode::Vertical);
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    ///
    /// [`ClimateMode::Dry`]: crate::ClimateMode::Dry
    /// [`SwingMode::Vertical`]: crate::SwingMode::Vertical
    pub fn new(power: P, climate: C) -> Self {
        Self { power, climate }
    }
}

impl<P, C> Sealed for Heater<P, C> {}

impl<P: PowerControl, C> PowerControl for Heater<P, C> {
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

impl<P, C: ClimateControl> ClimateControl for Heater<P, C> {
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
