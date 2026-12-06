//! The [`AirPurifier`] device: built from a power backend and a speed backend.
//!
//! The type is re-exported as [`crate::devices::AirPurifier`] and as
//! [`crate::AirPurifier`].

use crate::error::DeviceError;
use crate::traits::{PowerControl, Sealed, SpeedControl};
use crate::types::Speed;

/// An air purifier that combines a power backend and a speed backend, and
/// implements [`PowerControl`] and [`SpeedControl`].
///
/// `P` is the power backend, which holds the power state, and `S` is the speed
/// backend, which holds the speed. [`new`] requires `P` to implement
/// [`PowerControl`] and `S` to implement [`SpeedControl`], and it takes the
/// power backend first. An air purifier has the same backends and implements
/// the same traits as a [`Fan`].
///
/// The air purifier adds no behavior of its own. Its [`turn_on`], [`turn_off`]
/// and [`is_on`] pass each call on to the power backend, and its [`set_speed`]
/// and [`speed`] pass each call on to the speed backend. Each method returns
/// the result from its corresponding backend method. [`toggle`] and [`reset`]
/// are default methods of [`PowerControl`]. The air purifier runs them on its
/// own `is_on`, `turn_on` and `turn_off`, and it does not call a `toggle` or a
/// `reset` of the power backend.
///
/// A speed is a level of the speed capability, not a power state.
/// [`Speed::Off`] is a speed, and an air purifier can be on at it. With the
/// mock backends, every method that changes the power or the speed returns
/// `Ok(())`, setting a speed does not change the power state, and a power
/// change keeps the speed; see [independent capabilities].
///
/// This crate does not read sensors and has no control strategy. Code that
/// chooses a speed from an air-quality reading, such as the auto mode in the
/// `advanced_air_purifier` example, is application code, and the application
/// supplies the reading. The example uses made-up readings. See [devices] for
/// what the devices have in common.
///
/// # Examples
///
/// With the mock backends, an air purifier accepts every speed with the power
/// off and with the power on, and no speed changes the power state. Every
/// method that changes the power keeps the speed, from either power state and
/// with the speed at [`Speed::Off`] and at [`Speed::Medium`]. Each call returns
/// `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockPower, MockSpeed};
/// use ind_io::traits::{PowerControl, SpeedControl};
/// use ind_io::{AirPurifier, DeviceError, Speed};
///
/// type Call =
///     fn(&mut AirPurifier<MockPower, MockSpeed>) -> Result<(), DeviceError>;
///
/// let speeds = [
///     Speed::Off,
///     Speed::Low,
///     Speed::Medium,
///     Speed::High,
///     Speed::Turbo,
/// ];
/// let power_calls: [Call; 4] = [
///     AirPurifier::turn_on,
///     AirPurifier::turn_off,
///     AirPurifier::toggle,
///     AirPurifier::reset,
/// ];
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut purifier = AirPurifier::new(power, MockSpeed::new());
///
///     for speed in speeds {
///         assert_eq!(purifier.set_speed(speed), Ok(()));
///         assert_eq!(purifier.speed(), speed);
///         assert_eq!(purifier.is_on(), on);
///     }
/// }
///
/// for call in power_calls {
///     for on in [false, true] {
///         for speed in [Speed::Off, Speed::Medium] {
///             let power = MockPower::with_state(on);
///             let mut purifier = AirPurifier::new(power, MockSpeed::new());
///             purifier.set_speed(speed)?;
///
///             assert_eq!(call(&mut purifier), Ok(()));
///             assert_eq!(purifier.speed(), speed);
///         }
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: AirPurifier::new
/// [`Fan`]: crate::Fan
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
pub struct AirPurifier<P, S> {
    power: P,
    speed: S,
}

impl<P: PowerControl, S: SpeedControl> AirPurifier<P, S> {
    /// Creates an air purifier from a power backend and a speed backend.
    ///
    /// The air purifier starts in the state of its backends: `new` does not
    /// change either of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this air purifier is built from a power backend
    /// that is on and a speed backend that is at [`Speed::High`], and it starts
    /// on at that speed:
    ///
    /// ```
    /// use ind_io::mock::{MockPower, MockSpeed};
    /// use ind_io::traits::{PowerControl, SpeedControl};
    /// use ind_io::{AirPurifier, Speed};
    ///
    /// let mut mock_speed = MockSpeed::new();
    /// mock_speed.set_speed(Speed::High)?;
    ///
    /// let purifier =
    ///     AirPurifier::new(MockPower::with_state(true), mock_speed);
    /// assert!(purifier.is_on());
    /// assert_eq!(purifier.speed(), Speed::High);
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    ///
    /// [`Speed::High`]: crate::Speed::High
    pub fn new(power: P, speed: S) -> Self {
        Self { power, speed }
    }
}

impl<P, S> Sealed for AirPurifier<P, S> {}

impl<P: PowerControl, S> PowerControl for AirPurifier<P, S> {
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

impl<P, S: SpeedControl> SpeedControl for AirPurifier<P, S> {
    fn set_speed(&mut self, speed: Speed) -> Result<(), DeviceError> {
        self.speed.set_speed(speed)
    }

    fn speed(&self) -> Speed {
        self.speed.speed()
    }
}
