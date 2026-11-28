//! The [`MockSpeed`] backend: an in-memory speed.
//!
//! The type is re-exported as [`crate::mock::MockSpeed`].

use crate::error::DeviceError;
use crate::traits::{Sealed, SpeedControl};
use crate::types::Speed;

/// A mock backend that holds a [`Speed`] in memory and implements
/// [`SpeedControl`].
///
/// [`new`] creates the backend at [`Speed::Off`], and so does
/// `MockSpeed::default()`. `Off` is a level of the speed capability, not a
/// power state.
///
/// The backend holds the speed and no power state. It accepts every speed,
/// whether the device is on or off. Changing the power state does not change
/// the speed it holds; see [independent capabilities]. No call to the backend
/// returns an error: every call to [`set_speed`] returns `Ok(())`. See
/// [mock backends] for what the mock backends have in common.
///
/// # Examples
///
/// The backend starts at [`Speed::Off`] and stores each speed passed to
/// [`set_speed`]:
///
/// ```
/// use ind_io::mock::MockSpeed;
/// use ind_io::traits::SpeedControl;
/// use ind_io::Speed;
///
/// let mut backend = MockSpeed::new();
/// assert_eq!(backend.speed(), Speed::Off);
///
/// for speed in [
///     Speed::Low,
///     Speed::Medium,
///     Speed::High,
///     Speed::Turbo,
///     Speed::Off,
/// ] {
///     backend.set_speed(speed)?;
///     assert_eq!(backend.speed(), speed);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// A [`Fan`] that is built from the backend accepts every speed regardless of
/// whether its power is on or off. Setting a speed does not change the power
/// state, and turning the power on or off does not change the speed:
///
/// ```
/// use ind_io::mock::{MockPower, MockSpeed};
/// use ind_io::traits::{PowerControl, SpeedControl};
/// use ind_io::{Fan, Speed};
///
/// for on in [false, true] {
///     let mut fan = Fan::new(MockPower::with_state(on), MockSpeed::new());
///
///     for speed in [
///         Speed::Off,
///         Speed::Low,
///         Speed::Medium,
///         Speed::High,
///         Speed::Turbo,
///     ] {
///         fan.set_speed(speed)?;
///         assert_eq!(fan.speed(), speed);
///         assert_eq!(fan.is_on(), on);
///     }
///
///     fan.set_speed(Speed::Medium)?;
///     fan.turn_on()?;
///     assert_eq!(fan.speed(), Speed::Medium);
///     fan.turn_off()?;
///     assert_eq!(fan.speed(), Speed::Medium);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: MockSpeed::new
/// [`Fan`]: crate::Fan
/// [`Speed`]: crate::Speed
/// [`Speed::Off`]: crate::Speed::Off
/// [`SpeedControl`]: crate::traits::SpeedControl
/// [`set_speed`]: crate::traits::SpeedControl::set_speed
/// [independent capabilities]: crate::traits#independent-capabilities
/// [mock backends]: crate::mock
#[derive(Debug, Clone)]
pub struct MockSpeed {
    speed: Speed,
}

impl MockSpeed {
    /// Creates a speed backend at [`Speed::Off`].
    ///
    /// `MockSpeed::default()` creates the same backend.
    ///
    /// # Examples
    ///
    /// ```
    /// use ind_io::mock::MockSpeed;
    /// use ind_io::traits::SpeedControl;
    /// use ind_io::Speed;
    ///
    /// assert_eq!(MockSpeed::new().speed(), Speed::Off);
    /// assert_eq!(MockSpeed::default().speed(), Speed::Off);
    /// ```
    ///
    /// [`Speed::Off`]: crate::Speed::Off
    pub fn new() -> Self {
        Self { speed: Speed::Off }
    }
}

impl Default for MockSpeed {
    fn default() -> Self {
        Self::new()
    }
}

impl Sealed for MockSpeed {}

impl SpeedControl for MockSpeed {
    fn set_speed(&mut self, speed: Speed) -> Result<(), DeviceError> {
        self.speed = speed;
        Ok(())
    }

    fn speed(&self) -> Speed {
        self.speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off() {
        assert_eq!(MockSpeed::new().speed(), Speed::Off);
    }

    #[test]
    fn set_speed_updates_state() {
        let mut mock = MockSpeed::new();
        for speed in [
            Speed::Low,
            Speed::Medium,
            Speed::High,
            Speed::Turbo,
            Speed::Off,
        ] {
            mock.set_speed(speed).unwrap();
            assert_eq!(mock.speed(), speed);
        }
    }
}
