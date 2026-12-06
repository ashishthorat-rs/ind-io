//! The [`Fan`] device: built from a power backend and a speed backend.
//!
//! The type is re-exported as [`crate::devices::Fan`] and as [`crate::Fan`].

use crate::error::DeviceError;
use crate::traits::{PowerControl, Sealed, SpeedControl};
use crate::types::Speed;

/// A fan that combines a power backend and a speed backend, and implements
/// [`PowerControl`] and [`SpeedControl`].
///
/// `P` is the power backend, which holds the power state, and `S` is the speed
/// backend, which holds the speed. [`new`] requires `P` to implement
/// [`PowerControl`] and `S` to implement [`SpeedControl`], and it takes the
/// power backend first. A fan has the same backends and implements the same
/// traits as an [`AirPurifier`].
///
/// The fan adds no behavior of its own. Its [`turn_on`], [`turn_off`] and
/// [`is_on`] pass each call on to the power backend, and its [`set_speed`] and
/// [`speed`] pass each call on to the speed backend. Each method returns the
/// result from its corresponding backend method. [`toggle`] and [`reset`] are
/// default methods of [`PowerControl`]. The fan runs them on its own `is_on`,
/// `turn_on` and `turn_off`, and it does not call a `toggle` or a `reset` of
/// the power backend.
///
/// A speed is a level of the speed capability, not a power state.
/// [`Speed::Off`] is a speed, and a fan can be on at it. With the mock
/// backends, every method that changes the power or the speed returns `Ok(())`,
/// setting a speed does not change the power state, and a power change keeps
/// the speed; see [independent capabilities]. See [devices] for what the
/// devices have in common.
///
/// # Examples
///
/// With the mock backends, a fan accepts every speed with the power off and
/// with the power on, and no speed changes the power state. Every method that
/// changes the power keeps the speed, from either power state and with the
/// speed at [`Speed::Off`] and at [`Speed::Medium`]. Each call returns
/// `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockPower, MockSpeed};
/// use ind_io::traits::{PowerControl, SpeedControl};
/// use ind_io::{DeviceError, Fan, Speed};
///
/// type Call = fn(&mut Fan<MockPower, MockSpeed>) -> Result<(), DeviceError>;
///
/// let speeds = [
///     Speed::Off,
///     Speed::Low,
///     Speed::Medium,
///     Speed::High,
///     Speed::Turbo,
/// ];
/// let power_calls: [Call; 4] =
///     [Fan::turn_on, Fan::turn_off, Fan::toggle, Fan::reset];
///
/// for on in [false, true] {
///     let mut fan = Fan::new(MockPower::with_state(on), MockSpeed::new());
///
///     for speed in speeds {
///         assert_eq!(fan.set_speed(speed), Ok(()));
///         assert_eq!(fan.speed(), speed);
///         assert_eq!(fan.is_on(), on);
///     }
/// }
///
/// for call in power_calls {
///     for on in [false, true] {
///         for speed in [Speed::Off, Speed::Medium] {
///             let power = MockPower::with_state(on);
///             let mut fan = Fan::new(power, MockSpeed::new());
///             fan.set_speed(speed)?;
///
///             assert_eq!(call(&mut fan), Ok(()));
///             assert_eq!(fan.speed(), speed);
///         }
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: Fan::new
/// [`AirPurifier`]: crate::AirPurifier
/// [`PowerControl`]: crate::traits::PowerControl
/// [`SpeedControl`]: crate::traits::SpeedControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [`set_speed`]: crate::traits::SpeedControl::set_speed
/// [`speed`]: crate::traits::SpeedControl::speed
/// [`Speed::Off`]: crate::Speed::Off
/// [`Speed::Medium`]: crate::Speed::Medium
/// [independent capabilities]: crate::traits#independent-capabilities
/// [devices]: crate::devices
#[derive(Debug, Clone)]
pub struct Fan<P, S> {
    power: P,
    speed: S,
}

impl<P: PowerControl, S: SpeedControl> Fan<P, S> {
    /// Creates a fan from a power backend and a speed backend.
    ///
    /// The fan starts in the state of its backends: `new` does not change
    /// either of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this fan is built from a power backend that is
    /// on and a speed backend that is at [`Speed::High`], and it starts on at
    /// that speed:
    ///
    /// ```
    /// use ind_io::mock::{MockPower, MockSpeed};
    /// use ind_io::traits::{PowerControl, SpeedControl};
    /// use ind_io::{Fan, Speed};
    ///
    /// let mut mock_speed = MockSpeed::new();
    /// mock_speed.set_speed(Speed::High)?;
    ///
    /// let fan = Fan::new(MockPower::with_state(true), mock_speed);
    /// assert!(fan.is_on());
    /// assert_eq!(fan.speed(), Speed::High);
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    ///
    /// [`Speed::High`]: crate::Speed::High
    pub fn new(power: P, speed: S) -> Self {
        Self { power, speed }
    }
}

impl<P, S> Sealed for Fan<P, S> {}

impl<P: PowerControl, S> PowerControl for Fan<P, S> {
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

impl<P, S: SpeedControl> SpeedControl for Fan<P, S> {
    fn set_speed(&mut self, speed: Speed) -> Result<(), DeviceError> {
        self.speed.set_speed(speed)
    }

    fn speed(&self) -> Speed {
        self.speed.speed()
    }
}
