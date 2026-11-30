//! The [`MockMedia`] backend: an in-memory channel, volume and mute state.
//!
//! The type is re-exported as [`crate::mock::MockMedia`].

use crate::error::DeviceError;
use crate::traits::{MediaControl, Sealed};

const MIN_CHANNEL: u32 = 1;
const MAX_VOLUME: u8 = 100;

/// A mock backend that holds a channel, a volume and a mute state in memory
/// and implements [`MediaControl`].
///
/// [`new`] creates the backend at channel 1, at a volume of 0 and not muted,
/// and so does `MockMedia::default()`. Channel numbers start at 1. The volume
/// is a value from 0 to 100. It is the volume that the backend holds, not a
/// measure of how loud the sound is. A volume of 0 is a level, not a power
/// state, and it is not the same as muted.
///
/// On this backend, [`set_channel`] rejects channel 0, and [`set_volume`]
/// rejects every volume above 100. Each rejection returns
/// [`DeviceError::InvalidInput`] and leaves the channel or the volume as it
/// was. The highest channel of this backend is `u32::MAX`. The mock backend
/// enforces these limits. The limits have not been checked against a real
/// backend. The backend returns no other error.
///
/// Each channel and volume step changes its value by 1, unless the value is
/// already at its limit. [`channel_up`] stops at `u32::MAX`, [`channel_down`]
/// at 1, [`volume_up`] at 100 and [`volume_down`] at 0. A step at its limit
/// leaves the value as it was and returns `Ok`.
///
/// Mute and volume are independent in both directions. Muting keeps the volume,
/// and no call that changes the volume changes the mute state. Calling [`mute`]
/// when already muted, or [`unmute`] when already unmuted, leaves the mute
/// state unchanged. [`toggle_mute`] is a default method of the trait, which the
/// backend does not replace.
///
/// The backend holds no power state. It accepts a channel and a volume whether
/// the device is on or off. Changing the power state does not change the
/// channel, the volume or the mute state it holds; see [independent
/// capabilities]. See [mock backends] for what the mock backends have in
/// common.
///
/// # Examples
///
/// The channel starts at 1. The backend rejects channel 0 and leaves the
/// channel as it was:
///
/// ```
/// use ind_io::mock::MockMedia;
/// use ind_io::traits::MediaControl;
/// use ind_io::DeviceError;
///
/// let mut backend = MockMedia::new();
/// assert_eq!(backend.channel(), 1);
///
/// backend.set_channel(5)?;
/// let result = backend.set_channel(0);
/// assert_eq!(result, Err(DeviceError::InvalidInput));
/// assert_eq!(backend.channel(), 5);
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// A channel step moves the channel by 1 and stops at channel 1 and at
/// `u32::MAX`:
///
/// ```
/// use ind_io::mock::MockMedia;
/// use ind_io::traits::MediaControl;
///
/// let mut backend = MockMedia::new();
///
/// backend.set_channel(5)?;
/// backend.channel_up()?;
/// assert_eq!(backend.channel(), 6);
/// backend.channel_down()?;
/// assert_eq!(backend.channel(), 5);
///
/// backend.set_channel(1)?;
/// backend.channel_down()?;
/// assert_eq!(backend.channel(), 1);
///
/// backend.set_channel(u32::MAX)?;
/// backend.channel_up()?;
/// assert_eq!(backend.channel(), u32::MAX);
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// The volume starts at 0. The backend accepts every value from 0 to 100 and
/// rejects every value above 100. A rejected value leaves the volume as it
/// was:
///
/// ```
/// use ind_io::mock::MockMedia;
/// use ind_io::traits::MediaControl;
/// use ind_io::DeviceError;
///
/// let mut backend = MockMedia::new();
/// assert_eq!(backend.volume(), 0);
///
/// for volume in 0..=100 {
///     backend.set_volume(volume)?;
///     assert_eq!(backend.volume(), volume);
/// }
///
/// backend.set_volume(40)?;
/// for volume in 101..=u8::MAX {
///     let result = backend.set_volume(volume);
///     assert_eq!(result, Err(DeviceError::InvalidInput));
///     assert_eq!(backend.volume(), 40);
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// A volume step moves the volume by 1 and stops at 0 and at 100:
///
/// ```
/// use ind_io::mock::MockMedia;
/// use ind_io::traits::MediaControl;
///
/// let mut backend = MockMedia::new();
///
/// backend.set_volume(40)?;
/// backend.volume_up()?;
/// assert_eq!(backend.volume(), 41);
/// backend.volume_down()?;
/// assert_eq!(backend.volume(), 40);
///
/// backend.set_volume(100)?;
/// backend.volume_up()?;
/// assert_eq!(backend.volume(), 100);
///
/// backend.set_volume(0)?;
/// backend.volume_down()?;
/// assert_eq!(backend.volume(), 0);
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// Muting, unmuting and toggling the mute state keep the volume. Muting twice
/// leaves the sound muted, and unmuting twice leaves it unmuted:
///
/// ```
/// use ind_io::mock::MockMedia;
/// use ind_io::traits::MediaControl;
///
/// let mut backend = MockMedia::new();
/// backend.set_volume(30)?;
///
/// for _ in 0..2 {
///     backend.mute()?;
///     assert!(backend.is_muted());
///     assert_eq!(backend.volume(), 30);
/// }
/// for _ in 0..2 {
///     backend.unmute()?;
///     assert!(!backend.is_muted());
///     assert_eq!(backend.volume(), 30);
/// }
///
/// backend.toggle_mute()?;
/// assert!(backend.is_muted());
/// assert_eq!(backend.volume(), 30);
/// backend.toggle_mute()?;
/// assert!(!backend.is_muted());
/// assert_eq!(backend.volume(), 30);
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// No call that changes the volume changes the mute state, whether the sound
/// is muted or not. A volume of 0 does not mute the sound either. The example
/// sets every volume from 0 to 100 and steps up and down from each one:
///
/// ```
/// use ind_io::mock::MockMedia;
/// use ind_io::traits::MediaControl;
///
/// for muted in [false, true] {
///     let mut backend = MockMedia::new();
///     if muted {
///         backend.mute()?;
///     } else {
///         backend.unmute()?;
///     }
///
///     for volume in 0..=100 {
///         backend.set_volume(volume)?;
///         assert_eq!(backend.is_muted(), muted);
///
///         backend.volume_up()?;
///         assert_eq!(backend.is_muted(), muted);
///
///         backend.set_volume(volume)?;
///         backend.volume_down()?;
///         assert_eq!(backend.is_muted(), muted);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// A [`Television`] that is built from the backend accepts a channel and a
/// volume, including a volume of 0, with the power off and with the power on.
/// Setting them does not change the power state. Turning the power on or off
/// keeps the channel, the volume and the mute state, whether the sound is
/// muted or not:
///
/// ```
/// use ind_io::mock::{MockMedia, MockPower};
/// use ind_io::traits::{MediaControl, PowerControl};
/// use ind_io::Television;
///
/// for on in [false, true] {
///     for muted in [false, true] {
///         let power = MockPower::with_state(on);
///         let mut tv = Television::new(power, MockMedia::new());
///
///         tv.set_volume(0)?;
///         assert_eq!(tv.is_on(), on);
///
///         tv.set_channel(7)?;
///         tv.set_volume(30)?;
///         if muted {
///             tv.mute()?;
///         } else {
///             tv.unmute()?;
///         }
///         assert_eq!(tv.is_on(), on);
///
///         tv.turn_on()?;
///         assert_eq!(tv.channel(), 7);
///         assert_eq!(tv.volume(), 30);
///         assert_eq!(tv.is_muted(), muted);
///
///         tv.turn_off()?;
///         assert_eq!(tv.channel(), 7);
///         assert_eq!(tv.volume(), 30);
///         assert_eq!(tv.is_muted(), muted);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: MockMedia::new
/// [`Television`]: crate::Television
/// [`set_channel`]: crate::traits::MediaControl::set_channel
/// [`set_volume`]: crate::traits::MediaControl::set_volume
/// [`channel_up`]: crate::traits::MediaControl::channel_up
/// [`channel_down`]: crate::traits::MediaControl::channel_down
/// [`volume_up`]: crate::traits::MediaControl::volume_up
/// [`volume_down`]: crate::traits::MediaControl::volume_down
/// [`mute`]: crate::traits::MediaControl::mute
/// [`unmute`]: crate::traits::MediaControl::unmute
/// [`toggle_mute`]: crate::traits::MediaControl::toggle_mute
/// [`MediaControl`]: crate::traits::MediaControl
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [mock backends]: crate::mock
#[derive(Debug, Clone)]
pub struct MockMedia {
    channel: u32,
    volume: u8,
    muted: bool,
}

impl MockMedia {
    /// Creates a media backend at channel 1, at a volume of 0 and not muted.
    ///
    /// `MockMedia::default()` creates the same backend.
    ///
    /// # Examples
    ///
    /// ```
    /// use ind_io::mock::MockMedia;
    /// use ind_io::traits::MediaControl;
    ///
    /// for backend in [MockMedia::new(), MockMedia::default()] {
    ///     assert_eq!(backend.channel(), 1);
    ///     assert_eq!(backend.volume(), 0);
    ///     assert!(!backend.is_muted());
    /// }
    /// ```
    pub fn new() -> Self {
        Self {
            channel: MIN_CHANNEL,
            volume: 0,
            muted: false,
        }
    }
}

impl Default for MockMedia {
    fn default() -> Self {
        Self::new()
    }
}

impl Sealed for MockMedia {}

impl MediaControl for MockMedia {
    fn channel_up(&mut self) -> Result<(), DeviceError> {
        self.channel = self.channel.saturating_add(1);
        Ok(())
    }

    fn channel_down(&mut self) -> Result<(), DeviceError> {
        if self.channel > MIN_CHANNEL {
            self.channel -= 1;
        }
        Ok(())
    }

    fn set_channel(&mut self, channel: u32) -> Result<(), DeviceError> {
        if channel < MIN_CHANNEL {
            return Err(DeviceError::InvalidInput);
        }
        self.channel = channel;
        Ok(())
    }

    fn set_volume(&mut self, volume: u8) -> Result<(), DeviceError> {
        if volume > MAX_VOLUME {
            return Err(DeviceError::InvalidInput);
        }
        self.volume = volume;
        Ok(())
    }

    fn volume_up(&mut self) -> Result<(), DeviceError> {
        if self.volume < MAX_VOLUME {
            self.volume += 1;
        }
        Ok(())
    }

    fn volume_down(&mut self) -> Result<(), DeviceError> {
        self.volume = self.volume.saturating_sub(1);
        Ok(())
    }

    fn mute(&mut self) -> Result<(), DeviceError> {
        self.muted = true;
        Ok(())
    }

    fn unmute(&mut self) -> Result<(), DeviceError> {
        self.muted = false;
        Ok(())
    }

    fn is_muted(&self) -> bool {
        self.muted
    }

    fn channel(&self) -> u32 {
        self.channel
    }

    fn volume(&self) -> u8 {
        self.volume
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_on_channel_one_silent_and_unmuted() {
        let mock = MockMedia::new();
        assert_eq!(mock.channel(), 1);
        assert_eq!(mock.volume(), 0);
        assert!(!mock.is_muted());
    }

    #[test]
    fn channel_up_and_down_step_by_one() {
        let mut mock = MockMedia::new();
        mock.channel_up().unwrap();
        mock.channel_up().unwrap();
        assert_eq!(mock.channel(), 3);
        mock.channel_down().unwrap();
        assert_eq!(mock.channel(), 2);
    }

    #[test]
    fn channel_down_reaches_and_stops_at_first_channel() {
        let mut mock = MockMedia::new();
        mock.channel_up().unwrap();
        mock.channel_down().unwrap();
        assert_eq!(mock.channel(), 1);
        mock.channel_down().unwrap();
        assert_eq!(mock.channel(), 1);
    }

    #[test]
    fn channel_up_does_not_overflow() {
        let mut mock = MockMedia::new();
        mock.set_channel(u32::MAX).unwrap();
        mock.channel_up().unwrap();
        assert_eq!(mock.channel(), u32::MAX);
    }

    #[test]
    fn set_channel_accepts_valid_and_rejects_zero() {
        let mut mock = MockMedia::new();
        mock.set_channel(47).unwrap();
        assert_eq!(mock.channel(), 47);
        assert_eq!(mock.set_channel(0), Err(DeviceError::InvalidInput));
        assert_eq!(mock.channel(), 47);
        mock.set_channel(1).unwrap();
        assert_eq!(mock.channel(), 1);
    }

    #[test]
    fn volume_up_and_down_step_by_one() {
        let mut mock = MockMedia::new();
        mock.volume_up().unwrap();
        mock.volume_up().unwrap();
        assert_eq!(mock.volume(), 2);
        mock.volume_down().unwrap();
        assert_eq!(mock.volume(), 1);
    }

    #[test]
    fn volume_stepping_reaches_and_stops_at_limits() {
        let mut mock = MockMedia::new();
        mock.set_volume(1).unwrap();
        mock.volume_down().unwrap();
        assert_eq!(mock.volume(), 0);
        mock.volume_down().unwrap();
        assert_eq!(mock.volume(), 0);

        mock.set_volume(99).unwrap();
        mock.volume_up().unwrap();
        assert_eq!(mock.volume(), 100);
        mock.volume_up().unwrap();
        assert_eq!(mock.volume(), 100);
    }

    #[test]
    fn set_volume_accepts_100_but_rejects_101() {
        let mut mock = MockMedia::new();
        mock.set_volume(100).unwrap();
        assert_eq!(mock.volume(), 100);
        assert_eq!(mock.set_volume(101), Err(DeviceError::InvalidInput));
        assert_eq!(mock.volume(), 100);
    }

    #[test]
    fn mute_and_unmute_are_idempotent_and_keep_volume() {
        let mut mock = MockMedia::new();
        mock.set_volume(30).unwrap();

        mock.mute().unwrap();
        mock.mute().unwrap();
        assert!(mock.is_muted());
        assert_eq!(mock.volume(), 30);

        mock.unmute().unwrap();
        mock.unmute().unwrap();
        assert!(!mock.is_muted());
        assert_eq!(mock.volume(), 30);
    }

    #[test]
    fn toggle_mute_flips_state_both_ways() {
        let mut mock = MockMedia::new();
        mock.toggle_mute().unwrap();
        assert!(mock.is_muted());
        mock.toggle_mute().unwrap();
        assert!(!mock.is_muted());
    }

    #[test]
    fn volume_changes_do_not_affect_mute_state() {
        let mut mock = MockMedia::new();
        mock.mute().unwrap();
        mock.set_volume(50).unwrap();
        mock.volume_up().unwrap();
        assert!(mock.is_muted());
        assert_eq!(mock.volume(), 51);
    }
}
