//! The [`AirConditioner`] device: built from a power backend, a speed backend
//! and a climate backend.
//!
//! The type is re-exported as [`crate::devices::AirConditioner`] and as
//! [`crate::AirConditioner`].

use crate::error::DeviceError;
use crate::traits::{ClimateControl, PowerControl, Sealed, SpeedControl};
use crate::types::{ClimateMode, Speed, SwingMode};

/// An air conditioner that combines a power backend, a speed backend and a
/// climate backend, and implements [`PowerControl`], [`SpeedControl`] and
/// [`ClimateControl`].
///
/// `P` is the power backend, which holds the power state, `S` is the speed
/// backend, which holds the speed, and `C` is the climate backend, which holds
/// the target temperature, the climate mode and the swing mode. [`new`]
/// requires `P` to implement [`PowerControl`], `S` to implement
/// [`SpeedControl`] and `C` to implement [`ClimateControl`], and it takes the
/// backends in that order.
///
/// The air conditioner adds no behavior of its own. Its [`turn_on`],
/// [`turn_off`] and [`is_on`] pass each call on to the power backend, its
/// [`set_speed`] and [`speed`] pass each call on to the speed backend, and its
/// [`ClimateControl`] methods pass each call on to the climate backend. Each
/// method returns the result from its corresponding backend method. [`toggle`]
/// and [`reset`] are default methods of [`PowerControl`]. The air conditioner
/// runs them on its own `is_on`, `turn_on` and `turn_off`, and it does not call
/// a `toggle` or a `reset` of the power backend.
///
/// A speed is a level of the speed capability, not a power state.
/// [`Speed::Off`] is a speed, and an air conditioner can be on at it. The
/// target temperature, the mode and the swing mode are levels of the climate
/// capability, not power states. With the mock backends, each setter changes
/// only its own value and keeps the power state, and every method that changes
/// the power returns `Ok(())` and keeps the speed, the target temperature, the
/// mode and the swing mode; see [independent capabilities].
///
/// The air conditioner does not restrict the climate mode. It passes every
/// [`ClimateMode`] on to the climate backend. The crate attaches no behavior to
/// a mode or a swing mode: a backend decides what each does, and whether the
/// backend offers it.
///
/// The temperature of an air conditioner is the configured target and not a
/// measurement: [`temperature`] returns the target that the climate backend
/// holds. This crate does not read sensors and has no control strategy.
///
/// The air conditioner sets no limit on the target temperature. An application
/// that needs a limit applies it before it calls [`set_temperature`].
///
/// With [`MockClimate`], [`set_temperature`] accepts targets below 0 and above
/// 30, such as -5.5 and 45.0, and rejects NaN and infinity with
/// [`DeviceError::InvalidInput`]. A rejected value leaves the speed, the
/// temperature, the mode, the swing mode and the power state as they were. The
/// mock backend enforces this validation rule. The rule has not been checked
/// against a real backend. See [devices] for what the devices have in common.
///
/// # Examples
///
/// With the mock backends, an air conditioner accepts every speed, every
/// climate mode, every swing mode and the targets that the example lists, with
/// the power off and with the power on. Each setter changes only its own value:
/// the other values and the power state stay as they were. Each call returns
/// `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower, MockSpeed};
/// use ind_io::traits::{ClimateControl, PowerControl, SpeedControl};
/// use ind_io::{AirConditioner, ClimateMode, Speed, SwingMode};
///
/// type Ac = AirConditioner<MockPower, MockSpeed, MockClimate>;
/// type State = (bool, Speed, f32, ClimateMode, SwingMode);
///
/// // The power state, the speed, the target, the mode and the swing mode.
/// fn state(ac: &Ac) -> State {
///     (ac.is_on(), ac.speed(), ac.temperature(), ac.mode(), ac.swing())
/// }
///
/// let speeds = [
///     Speed::Off,
///     Speed::Low,
///     Speed::Medium,
///     Speed::High,
///     Speed::Turbo,
/// ];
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
///     let mut ac =
///         AirConditioner::new(power, MockSpeed::new(), MockClimate::new());
///     ac.set_speed(Speed::Low)?;
///     ac.set_temperature(21.0)?;
///     ac.set_mode(ClimateMode::Dry)?;
///     ac.set_swing(SwingMode::Both)?;
///
///     for speed in speeds {
///         assert_eq!(ac.set_speed(speed), Ok(()));
///         let expected = (on, speed, 21.0, ClimateMode::Dry, SwingMode::Both);
///         assert_eq!(state(&ac), expected);
///     }
///
///     ac.set_speed(Speed::Low)?;
///     for mode in modes {
///         assert_eq!(ac.set_mode(mode), Ok(()));
///         let expected = (on, Speed::Low, 21.0, mode, SwingMode::Both);
///         assert_eq!(state(&ac), expected);
///     }
///
///     ac.set_mode(ClimateMode::Dry)?;
///     for swing in swings {
///         assert_eq!(ac.set_swing(swing), Ok(()));
///         let expected = (on, Speed::Low, 21.0, ClimateMode::Dry, swing);
///         assert_eq!(state(&ac), expected);
///     }
///
///     ac.set_swing(SwingMode::Both)?;
///     for celsius in targets {
///         assert_eq!(ac.set_temperature(celsius), Ok(()));
///         let expected =
///             (on, Speed::Low, celsius, ClimateMode::Dry, SwingMode::Both);
///         assert_eq!(state(&ac), expected);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, every method that changes the power keeps the speed,
/// the target temperature, the mode and the swing mode of an air conditioner,
/// from either power state and with the speed at [`Speed::Off`] and at
/// [`Speed::High`]. Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower, MockSpeed};
/// use ind_io::traits::{ClimateControl, PowerControl, SpeedControl};
/// use ind_io::{AirConditioner, ClimateMode, DeviceError, Speed, SwingMode};
///
/// type Ac = AirConditioner<MockPower, MockSpeed, MockClimate>;
/// type Call = fn(&mut Ac) -> Result<(), DeviceError>;
///
/// let power_calls: [Call; 4] =
///     [Ac::turn_on, Ac::turn_off, Ac::toggle, Ac::reset];
///
/// for call in power_calls {
///     for on in [false, true] {
///         for speed in [Speed::Off, Speed::High] {
///             let mut ac = AirConditioner::new(
///                 MockPower::with_state(on),
///                 MockSpeed::new(),
///                 MockClimate::new(),
///             );
///             ac.set_speed(speed)?;
///             ac.set_temperature(24.0)?;
///             ac.set_mode(ClimateMode::Dry)?;
///             ac.set_swing(SwingMode::Vertical)?;
///
///             assert_eq!(call(&mut ac), Ok(()));
///             assert_eq!(ac.speed(), speed);
///             assert_eq!(ac.temperature(), 24.0);
///             assert_eq!(ac.mode(), ClimateMode::Dry);
///             assert_eq!(ac.swing(), SwingMode::Vertical);
///         }
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, an air conditioner rejects NaN and infinity as a
/// target temperature, with the power off and with the power on. Each call
/// returns [`DeviceError::InvalidInput`], and a rejected value leaves the
/// speed, the temperature, the mode, the swing mode and the power state as they
/// were:
///
/// ```
/// use ind_io::mock::{MockClimate, MockPower, MockSpeed};
/// use ind_io::traits::{ClimateControl, PowerControl, SpeedControl};
/// use ind_io::{AirConditioner, ClimateMode, DeviceError, Speed, SwingMode};
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut ac =
///         AirConditioner::new(power, MockSpeed::new(), MockClimate::new());
///     ac.set_speed(Speed::Medium)?;
///     ac.set_temperature(21.0)?;
///     ac.set_mode(ClimateMode::Dry)?;
///     ac.set_swing(SwingMode::Both)?;
///
///     for celsius in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
///         let result = ac.set_temperature(celsius);
///         assert_eq!(result, Err(DeviceError::InvalidInput));
///         assert_eq!(ac.speed(), Speed::Medium);
///         assert_eq!(ac.temperature(), 21.0);
///         assert_eq!(ac.mode(), ClimateMode::Dry);
///         assert_eq!(ac.swing(), SwingMode::Both);
///         assert_eq!(ac.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: AirConditioner::new
/// [`PowerControl`]: crate::traits::PowerControl
/// [`SpeedControl`]: crate::traits::SpeedControl
/// [`ClimateControl`]: crate::traits::ClimateControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [`set_speed`]: crate::traits::SpeedControl::set_speed
/// [`speed`]: crate::traits::SpeedControl::speed
/// [`set_temperature`]: crate::traits::ClimateControl::set_temperature
/// [`temperature`]: crate::traits::ClimateControl::temperature
/// [`Speed::Off`]: crate::Speed::Off
/// [`Speed::High`]: crate::Speed::High
/// [`ClimateMode`]: crate::ClimateMode
/// [`MockClimate`]: crate::mock::MockClimate
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [devices]: crate::devices
#[derive(Debug, Clone)]
pub struct AirConditioner<P, S, C> {
    power: P,
    speed: S,
    climate: C,
}

impl<P: PowerControl, S: SpeedControl, C: ClimateControl> AirConditioner<P, S, C> {
    /// Creates an air conditioner from a power backend, a speed backend and a
    /// climate backend.
    ///
    /// The air conditioner starts in the state of its backends: `new` does not
    /// change any of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this air conditioner is built from a power
    /// backend that is on, a speed backend that is at [`Speed::High`] and a
    /// climate backend that is at a target of 24.0 degrees Celsius, in the mode
    /// [`ClimateMode::Dry`] with the swing mode [`SwingMode::Vertical`], and it
    /// starts on in that state:
    ///
    /// ```
    /// use ind_io::mock::{MockClimate, MockPower, MockSpeed};
    /// use ind_io::traits::{ClimateControl, PowerControl, SpeedControl};
    /// use ind_io::{AirConditioner, ClimateMode, Speed, SwingMode};
    ///
    /// let mut mock_speed = MockSpeed::new();
    /// mock_speed.set_speed(Speed::High)?;
    ///
    /// let mut mock_climate = MockClimate::new();
    /// mock_climate.set_temperature(24.0)?;
    /// mock_climate.set_mode(ClimateMode::Dry)?;
    /// mock_climate.set_swing(SwingMode::Vertical)?;
    ///
    /// let power = MockPower::with_state(true);
    /// let ac = AirConditioner::new(power, mock_speed, mock_climate);
    /// assert!(ac.is_on());
    /// assert_eq!(ac.speed(), Speed::High);
    /// assert_eq!(ac.temperature(), 24.0);
    /// assert_eq!(ac.mode(), ClimateMode::Dry);
    /// assert_eq!(ac.swing(), SwingMode::Vertical);
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    ///
    /// [`Speed::High`]: crate::Speed::High
    /// [`ClimateMode::Dry`]: crate::ClimateMode::Dry
    /// [`SwingMode::Vertical`]: crate::SwingMode::Vertical
    pub fn new(power: P, speed: S, climate: C) -> Self {
        Self {
            power,
            speed,
            climate,
        }
    }
}

impl<P, S, C> Sealed for AirConditioner<P, S, C> {}

impl<P: PowerControl, S, C> PowerControl for AirConditioner<P, S, C> {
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

impl<P, S: SpeedControl, C> SpeedControl for AirConditioner<P, S, C> {
    fn set_speed(&mut self, speed: Speed) -> Result<(), DeviceError> {
        self.speed.set_speed(speed)
    }

    fn speed(&self) -> Speed {
        self.speed.speed()
    }
}

impl<P, S, C: ClimateControl> ClimateControl for AirConditioner<P, S, C> {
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
