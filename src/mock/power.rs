//! The [`MockPower`] backend: an in-memory power state.
//!
//! The type is re-exported as [`crate::mock::MockPower`].

use crate::error::DeviceError;
use crate::traits::{PowerControl, Sealed};

/// A mock backend that holds the power state in memory and implements
/// [`PowerControl`].
///
/// The power state is on or off. [`new`] and `MockPower::default()` create the
/// backend in the off state, while [`with_state`] creates it in the state that
/// you give.
///
/// The backend holds the power state and no value of another capability. A
/// device keeps those values in its other backends, and a power change reaches
/// only this backend, so it leaves their values alone. See [independent
/// capabilities].
///
/// The backend implements [`turn_on`], [`turn_off`] and [`is_on`]. [`toggle`]
/// and [`reset`] are default methods of the trait, which the backend does not
/// replace, so they run on those three methods. No call to the backend
/// returns an error: every method that changes the power returns `Ok(())`. See
/// [mock backends] for what the mock backends have in common.
///
/// # Examples
///
/// The backend starts off. The example runs every method that changes the
/// power, including the default [`toggle`] and [`reset`] methods, and checks
/// the power state after each call. `toggle` flips the power state, and
/// `reset` leaves the power on, from either state:
///
/// ```
/// use ind_io::mock::MockPower;
/// use ind_io::traits::PowerControl;
///
/// let mut power = MockPower::new();
/// assert!(!power.is_on());
///
/// power.turn_on()?;
/// assert!(power.is_on());
///
/// power.turn_off()?;
/// assert!(!power.is_on());
///
/// power.toggle()?;
/// assert!(power.is_on());
/// power.toggle()?;
/// assert!(!power.is_on());
///
/// power.reset()?;
/// assert!(power.is_on());
/// power.reset()?;
/// assert!(power.is_on());
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// The example runs every method that changes the power, from each starting
/// state. Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::MockPower;
/// use ind_io::traits::PowerControl;
/// use ind_io::DeviceError;
///
/// let calls: [fn(&mut MockPower) -> Result<(), DeviceError>; 4] = [
///     MockPower::turn_on,
///     MockPower::turn_off,
///     MockPower::toggle,
///     MockPower::reset,
/// ];
///
/// for call in calls {
///     for on in [false, true] {
///         let mut power = MockPower::with_state(on);
///         assert_eq!(call(&mut power), Ok(()));
///     }
/// }
/// ```
///
/// A [`Light`] that is built from the backend and from [`MockLight`] keeps its
/// brightness when the power changes. The example changes the power with
/// [`turn_on`], [`turn_off`], [`toggle`] and [`reset`]:
///
/// ```
/// use ind_io::mock::{MockLight, MockPower};
/// use ind_io::traits::{LightControl, PowerControl};
/// use ind_io::Light;
///
/// for on in [false, true] {
///     let mut light = Light::new(MockPower::with_state(on), MockLight::new());
///     light.set_brightness(70)?;
///
///     light.turn_on()?;
///     assert!(light.is_on());
///     assert_eq!(light.brightness(), 70);
///
///     light.turn_off()?;
///     assert!(!light.is_on());
///     assert_eq!(light.brightness(), 70);
///
///     light.toggle()?;
///     assert!(light.is_on());
///     assert_eq!(light.brightness(), 70);
///
///     light.toggle()?;
///     assert!(!light.is_on());
///     assert_eq!(light.brightness(), 70);
///
///     light.reset()?;
///     assert!(light.is_on());
///     assert_eq!(light.brightness(), 70);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: MockPower::new
/// [`with_state`]: MockPower::with_state
/// [`Light`]: crate::Light
/// [`MockLight`]: crate::mock::MockLight
/// [`PowerControl`]: crate::traits::PowerControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [independent capabilities]: crate::traits#independent-capabilities
/// [mock backends]: crate::mock
#[derive(Debug, Default, Clone)]
pub struct MockPower {
    is_on: bool,
}

impl MockPower {
    /// Creates a power backend that is off.
    ///
    /// `MockPower::default()` creates the same backend.
    ///
    /// # Examples
    ///
    /// ```
    /// use ind_io::mock::MockPower;
    /// use ind_io::traits::PowerControl;
    ///
    /// assert!(!MockPower::new().is_on());
    /// assert!(!MockPower::default().is_on());
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a power backend in the state that `is_on` gives: on if `is_on`
    /// is `true`, and off if it is `false`.
    ///
    /// # Examples
    ///
    /// A [`Switch`] that is built from the backend starts in the state that
    /// the argument gives:
    ///
    /// ```
    /// use ind_io::mock::MockPower;
    /// use ind_io::traits::PowerControl;
    /// use ind_io::Switch;
    ///
    /// let on = Switch::new(MockPower::with_state(true));
    /// assert!(on.is_on());
    ///
    /// let off = Switch::new(MockPower::with_state(false));
    /// assert!(!off.is_on());
    /// ```
    ///
    /// [`Switch`]: crate::Switch
    pub fn with_state(is_on: bool) -> Self {
        Self { is_on }
    }
}

impl Sealed for MockPower {}

impl PowerControl for MockPower {
    fn turn_on(&mut self) -> Result<(), DeviceError> {
        self.is_on = true;
        Ok(())
    }

    fn turn_off(&mut self) -> Result<(), DeviceError> {
        self.is_on = false;
        Ok(())
    }

    fn is_on(&self) -> bool {
        self.is_on
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_off_by_default() {
        assert!(!MockPower::new().is_on());
    }

    #[test]
    fn with_state_sets_initial_state() {
        assert!(MockPower::with_state(true).is_on());
        assert!(!MockPower::with_state(false).is_on());
    }

    #[test]
    fn turn_on_then_off() {
        let mut mock = MockPower::new();
        mock.turn_on().unwrap();
        assert!(mock.is_on());
        mock.turn_off().unwrap();
        assert!(!mock.is_on());
    }

    #[test]
    fn toggle_flips_state_both_ways() {
        let mut mock = MockPower::new();
        mock.toggle().unwrap();
        assert!(mock.is_on());
        mock.toggle().unwrap();
        assert!(!mock.is_on());
    }

    #[test]
    fn reset_leaves_the_device_on_from_either_state() {
        let mut starting_off = MockPower::with_state(false);
        starting_off.reset().unwrap();
        assert!(starting_off.is_on());

        let mut starting_on = MockPower::with_state(true);
        starting_on.reset().unwrap();
        assert!(starting_on.is_on());
    }

    #[test]
    fn default_methods_work_through_a_trait_object() {
        let mut mock = MockPower::new();
        let power: &mut dyn PowerControl = &mut mock;
        power.toggle().unwrap();
        power.reset().unwrap();
        assert!(power.is_on());
    }
}
