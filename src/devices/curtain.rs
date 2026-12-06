//! The [`Curtain`] device: built from a power backend and a position backend.
//!
//! The type is re-exported as [`crate::devices::Curtain`] and as
//! [`crate::Curtain`].

use crate::error::DeviceError;
use crate::traits::{PositionControl, PowerControl, Sealed};

/// A curtain that combines a power backend and a position backend, and
/// implements [`PowerControl`] and [`PositionControl`].
///
/// `P` is the power backend, which holds the power state, and `M` is the
/// position backend, which holds the position. [`new`] requires `P` to
/// implement [`PowerControl`] and `M` to implement [`PositionControl`], and it
/// takes the power backend first.
///
/// The curtain adds no behavior of its own. Its [`turn_on`], [`turn_off`] and
/// [`is_on`] pass each call on to the power backend, and its [`set_position`]
/// and [`position`] pass each call on to the position backend. Each method
/// returns the result from its corresponding backend method. [`toggle`] and
/// [`reset`] are default methods of [`PowerControl`]. The curtain runs them on
/// its own `is_on`, `turn_on` and `turn_off`, and it does not call a `toggle`
/// or a `reset` of the power backend. [`open`], [`close`], [`is_open`] and
/// [`is_closed`] are default methods of [`PositionControl`]. The curtain runs
/// them on its own `set_position` and `position`, and it does not call an
/// `open`, a `close`, an `is_open` or an `is_closed` of the position backend.
///
/// A position is a level of the position capability, not a power state. A
/// position of 0 is closed, and a curtain can be on at it. With the mock
/// backends, every method that changes the power returns `Ok(())`, setting a
/// position from 0 to 100 returns `Ok(())` and does not change the power state,
/// and a power change keeps the position; see [independent capabilities]. With
/// [`MockPosition`], [`set_position`] rejects every value above 100 with
/// [`DeviceError::InvalidInput`], and a rejected value leaves the position and
/// the power state as they were. The mock backend enforces this limit. The
/// limit has not been checked against a real backend. See [devices] for what
/// the devices have in common.
///
/// # Examples
///
/// With the mock backends, a curtain accepts every position from 0 to 100 with
/// the power off and with the power on, and no position changes the power
/// state. Every method that changes the power keeps the position, from either
/// power state and with a position of 0 and of 70. Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockPosition, MockPower};
/// use ind_io::traits::{PositionControl, PowerControl};
/// use ind_io::{Curtain, DeviceError};
///
/// type Call =
///     fn(&mut Curtain<MockPower, MockPosition>) -> Result<(), DeviceError>;
///
/// let power_calls: [Call; 4] = [
///     Curtain::turn_on,
///     Curtain::turn_off,
///     Curtain::toggle,
///     Curtain::reset,
/// ];
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut curtain = Curtain::new(power, MockPosition::new());
///
///     for percent in 0..=100 {
///         assert_eq!(curtain.set_position(percent), Ok(()));
///         assert_eq!(curtain.position(), percent);
///         assert_eq!(curtain.is_on(), on);
///     }
/// }
///
/// for call in power_calls {
///     for on in [false, true] {
///         for percent in [0, 70] {
///             let power = MockPower::with_state(on);
///             let mut curtain = Curtain::new(power, MockPosition::new());
///             curtain.set_position(percent)?;
///
///             assert_eq!(call(&mut curtain), Ok(()));
///             assert_eq!(curtain.position(), percent);
///         }
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, `close` and `open` move a curtain from a position of
/// 40 to 0 and then to 100, with the power off and with the power on. Each call
/// returns `Ok(())` and leaves the power state as it was. A curtain is closed
/// at 0, open at 100, and neither at 40:
///
/// ```
/// use ind_io::mock::{MockPosition, MockPower};
/// use ind_io::traits::{PositionControl, PowerControl};
/// use ind_io::Curtain;
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut curtain = Curtain::new(power, MockPosition::new());
///
///     curtain.set_position(40)?;
///     assert!(!curtain.is_closed());
///     assert!(!curtain.is_open());
///
///     assert_eq!(curtain.close(), Ok(()));
///     assert_eq!(curtain.position(), 0);
///     assert!(curtain.is_closed());
///     assert!(!curtain.is_open());
///     assert_eq!(curtain.is_on(), on);
///
///     assert_eq!(curtain.open(), Ok(()));
///     assert_eq!(curtain.position(), 100);
///     assert!(curtain.is_open());
///     assert!(!curtain.is_closed());
///     assert_eq!(curtain.is_on(), on);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, a curtain rejects every position above 100 with the
/// power off and with the power on. Each call returns
/// [`DeviceError::InvalidInput`], and a rejected value leaves the position and
/// the power state as they were:
///
/// ```
/// use ind_io::mock::{MockPosition, MockPower};
/// use ind_io::traits::{PositionControl, PowerControl};
/// use ind_io::{Curtain, DeviceError};
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut curtain = Curtain::new(power, MockPosition::new());
///     curtain.set_position(40)?;
///
///     for percent in 101..=u8::MAX {
///         let result = curtain.set_position(percent);
///         assert_eq!(result, Err(DeviceError::InvalidInput));
///         assert_eq!(curtain.position(), 40);
///         assert_eq!(curtain.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: Curtain::new
/// [`PowerControl`]: crate::traits::PowerControl
/// [`PositionControl`]: crate::traits::PositionControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [`set_position`]: crate::traits::PositionControl::set_position
/// [`position`]: crate::traits::PositionControl::position
/// [`open`]: crate::traits::PositionControl::open
/// [`close`]: crate::traits::PositionControl::close
/// [`is_open`]: crate::traits::PositionControl::is_open
/// [`is_closed`]: crate::traits::PositionControl::is_closed
/// [`MockPosition`]: crate::mock::MockPosition
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [devices]: crate::devices
#[derive(Debug, Clone)]
pub struct Curtain<P, M> {
    power: P,
    position: M,
}

impl<P: PowerControl, M: PositionControl> Curtain<P, M> {
    /// Creates a curtain from a power backend and a position backend.
    ///
    /// The curtain starts in the state of its backends: `new` does not change
    /// either of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this curtain is built from a power backend that
    /// is on and a position backend that is at a position of 60, and it starts
    /// on at that position:
    ///
    /// ```
    /// use ind_io::mock::{MockPosition, MockPower};
    /// use ind_io::traits::{PositionControl, PowerControl};
    /// use ind_io::Curtain;
    ///
    /// let mut mock_position = MockPosition::new();
    /// mock_position.set_position(60)?;
    ///
    /// let curtain = Curtain::new(MockPower::with_state(true), mock_position);
    /// assert!(curtain.is_on());
    /// assert_eq!(curtain.position(), 60);
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    pub fn new(power: P, position: M) -> Self {
        Self { power, position }
    }
}

impl<P, M> Sealed for Curtain<P, M> {}

impl<P: PowerControl, M> PowerControl for Curtain<P, M> {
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

impl<P, M: PositionControl> PositionControl for Curtain<P, M> {
    fn set_position(&mut self, percent: u8) -> Result<(), DeviceError> {
        self.position.set_position(percent)
    }

    fn position(&self) -> u8 {
        self.position.position()
    }
}
