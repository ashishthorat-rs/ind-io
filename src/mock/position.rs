//! The [`MockPosition`] backend: an in-memory position.
//!
//! The type is re-exported as [`crate::mock::MockPosition`].

use crate::error::DeviceError;
use crate::traits::{PositionControl, Sealed};
use crate::types::MAX_PERCENT;

/// A mock backend that holds a position in memory and implements
/// [`PositionControl`].
///
/// The position is a percentage from 0 to 100, where 0 is closed and 100 is
/// open. [`new`] creates the backend at a position of 0, which is closed, and
/// so does `MockPosition::default()`. A position of 0 is a level of this
/// capability, not a power state.
///
/// On this backend, [`set_position`] accepts every value from 0 to 100. It
/// rejects every value above 100 with [`DeviceError::InvalidInput`] and leaves
/// the position as it was. The mock backend enforces this limit. The limit has
/// not been checked against a real backend. The backend returns no other
/// error.
///
/// The backend implements [`set_position`] and [`position`]. [`open`],
/// [`close`], [`is_open`] and [`is_closed`] are default methods of the trait,
/// which the backend does not replace.
///
/// The backend holds the position and no power state. It accepts a position
/// whether the device is on or off. Changing the power state does not change
/// the position it holds; see [independent capabilities]. See [mock backends]
/// for what the mock backends have in common.
///
/// # Examples
///
/// The backend starts at a position of 0, which is closed. It accepts every
/// value from 0 to 100 and rejects every value above 100. A rejected value
/// leaves the position as it was:
///
/// ```
/// use ind_io::mock::MockPosition;
/// use ind_io::traits::PositionControl;
/// use ind_io::DeviceError;
///
/// let mut backend = MockPosition::new();
/// assert_eq!(backend.position(), 0);
/// assert!(backend.is_closed());
///
/// for percent in 0..=100 {
///     backend.set_position(percent)?;
///     assert_eq!(backend.position(), percent);
/// }
///
/// backend.set_position(40)?;
/// for percent in 101..=u8::MAX {
///     let result = backend.set_position(percent);
///     assert_eq!(result, Err(DeviceError::InvalidInput));
///     assert_eq!(backend.position(), 40);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`open`] sets the position to 100 and [`close`] sets it to 0. [`is_open`]
/// is `true` at 100 and at no other position, and [`is_closed`] is `true` at 0
/// and at no other position. A position between them is neither open nor
/// closed:
///
/// ```
/// use ind_io::mock::MockPosition;
/// use ind_io::traits::PositionControl;
///
/// let mut backend = MockPosition::new();
///
/// backend.open()?;
/// assert_eq!(backend.position(), 100);
///
/// backend.close()?;
/// assert_eq!(backend.position(), 0);
///
/// for percent in 0..=100 {
///     backend.set_position(percent)?;
///     let state = (backend.is_open(), backend.is_closed());
///     assert_eq!(state, (percent == 100, percent == 0));
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// A [`Curtain`] that is built from the backend accepts every position with
/// the power off and with the power on. No position changes the power state,
/// and neither does [`open`] or [`close`]. Turning the power on or off keeps
/// the position:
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
///     for percent in 0..=100 {
///         curtain.set_position(percent)?;
///         assert_eq!(curtain.position(), percent);
///         assert_eq!(curtain.is_on(), on);
///     }
///
///     curtain.close()?;
///     assert_eq!(curtain.position(), 0);
///     assert_eq!(curtain.is_on(), on);
///     curtain.open()?;
///     assert_eq!(curtain.position(), 100);
///     assert_eq!(curtain.is_on(), on);
///
///     curtain.set_position(70)?;
///     curtain.turn_on()?;
///     assert_eq!(curtain.position(), 70);
///     curtain.turn_off()?;
///     assert_eq!(curtain.position(), 70);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: MockPosition::new
/// [`Curtain`]: crate::Curtain
/// [`set_position`]: crate::traits::PositionControl::set_position
/// [`position`]: crate::traits::PositionControl::position
/// [`open`]: crate::traits::PositionControl::open
/// [`close`]: crate::traits::PositionControl::close
/// [`is_open`]: crate::traits::PositionControl::is_open
/// [`is_closed`]: crate::traits::PositionControl::is_closed
/// [`PositionControl`]: crate::traits::PositionControl
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [mock backends]: crate::mock
#[derive(Debug, Clone)]
pub struct MockPosition {
    position: u8,
}

impl MockPosition {
    /// Creates a position backend at a position of 0, which is closed.
    ///
    /// `MockPosition::default()` creates the same backend.
    ///
    /// # Examples
    ///
    /// ```
    /// use ind_io::mock::MockPosition;
    /// use ind_io::traits::PositionControl;
    ///
    /// let backend = MockPosition::new();
    /// assert_eq!(backend.position(), 0);
    /// assert!(backend.is_closed());
    ///
    /// let default = MockPosition::default();
    /// assert_eq!(default.position(), 0);
    /// assert!(default.is_closed());
    /// ```
    pub fn new() -> Self {
        Self { position: 0 }
    }
}

impl Default for MockPosition {
    fn default() -> Self {
        Self::new()
    }
}

impl Sealed for MockPosition {}

impl PositionControl for MockPosition {
    fn set_position(&mut self, percent: u8) -> Result<(), DeviceError> {
        if percent > MAX_PERCENT {
            return Err(DeviceError::InvalidInput);
        }
        self.position = percent;
        Ok(())
    }

    fn position(&self) -> u8 {
        self.position
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_closed() {
        let mock = MockPosition::new();
        assert_eq!(mock.position(), 0);
        assert!(mock.is_closed());
        assert!(!mock.is_open());
    }

    #[test]
    fn set_position_updates_state() {
        let mut mock = MockPosition::new();
        for percent in [50, 100, 0] {
            mock.set_position(percent).unwrap();
            assert_eq!(mock.position(), percent);
        }
    }

    #[test]
    fn set_position_rejects_values_above_100() {
        let mut mock = MockPosition::new();
        mock.set_position(40).unwrap();
        assert_eq!(mock.set_position(101), Err(DeviceError::InvalidInput));
        assert_eq!(mock.position(), 40);
    }

    #[test]
    fn open_and_close_reach_the_limits() {
        let mut mock = MockPosition::new();
        mock.open().unwrap();
        assert_eq!(mock.position(), 100);
        assert!(mock.is_open());
        mock.close().unwrap();
        assert_eq!(mock.position(), 0);
        assert!(mock.is_closed());
    }

    #[test]
    fn partial_position_is_neither_open_nor_closed() {
        let mut mock = MockPosition::new();
        mock.set_position(99).unwrap();
        assert!(!mock.is_open());
        assert!(!mock.is_closed());
    }
}
