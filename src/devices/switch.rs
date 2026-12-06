//! The [`Switch`] device: built from a power backend.
//!
//! The type is re-exported as [`crate::devices::Switch`] and as
//! [`crate::Switch`].

use crate::error::DeviceError;
use crate::traits::{PowerControl, Sealed};

/// A switch that holds a power backend and implements [`PowerControl`].
///
/// `P` is the power backend, which holds the power state. [`new`] requires `P`
/// to implement [`PowerControl`]. A switch has no capability other than power.
///
/// The switch adds no behavior of its own. Its [`turn_on`], [`turn_off`] and
/// [`is_on`] pass each call on to the power backend and return what the backend
/// returns. [`toggle`] and [`reset`] are default methods of [`PowerControl`].
/// The switch runs them on its own `is_on`, `turn_on` and `turn_off`, and it
/// does not call a `toggle` or a `reset` of the power backend. With the mock
/// backends, no call to a switch returns an error: every method that changes
/// the power returns `Ok(())`. See [devices] for what the devices have in
/// common.
///
/// # Examples
///
/// With the mock backends, the example runs every method that changes the
/// power, including the default [`toggle`] and [`reset`] methods, from each
/// starting state, and checks the power state after each call. Each call
/// returns `Ok(())`. `toggle` flips the power state, and `reset` leaves the
/// power on:
///
/// ```
/// use ind_io::mock::MockPower;
/// use ind_io::traits::PowerControl;
/// use ind_io::{DeviceError, Switch};
///
/// type Call = fn(&mut Switch<MockPower>) -> Result<(), DeviceError>;
///
/// // A call, and the power state that it leaves from a given starting state.
/// let calls: [(Call, fn(bool) -> bool); 4] = [
///     (Switch::turn_on, |_| true),
///     (Switch::turn_off, |_| false),
///     (Switch::toggle, |on| !on),
///     (Switch::reset, |_| true),
/// ];
///
/// for (call, after) in calls {
///     for on in [false, true] {
///         let mut switch = Switch::new(MockPower::with_state(on));
///         assert_eq!(call(&mut switch), Ok(()));
///         assert_eq!(switch.is_on(), after(on));
///     }
/// }
/// ```
///
/// [`new`]: Switch::new
/// [`PowerControl`]: crate::traits::PowerControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [devices]: crate::devices
#[derive(Debug, Clone)]
pub struct Switch<P> {
    power: P,
}

impl<P: PowerControl> Switch<P> {
    /// Creates a switch from a power backend.
    ///
    /// The switch starts in the state of its power backend: `new` does not
    /// change that state.
    ///
    /// # Examples
    ///
    /// With [`MockPower`], a switch that is built from a backend that is on is
    /// on, and a switch that is built from a backend that is off is off:
    ///
    /// ```
    /// use ind_io::mock::MockPower;
    /// use ind_io::traits::PowerControl;
    /// use ind_io::Switch;
    ///
    /// for on in [false, true] {
    ///     let switch = Switch::new(MockPower::with_state(on));
    ///     assert_eq!(switch.is_on(), on);
    /// }
    /// ```
    ///
    /// [`MockPower`]: crate::mock::MockPower
    pub fn new(power: P) -> Self {
        Self { power }
    }
}

impl<P> Sealed for Switch<P> {}

impl<P: PowerControl> PowerControl for Switch<P> {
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
