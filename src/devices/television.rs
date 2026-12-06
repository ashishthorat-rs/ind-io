//! The [`Television`] device: built from a power backend and a media backend.
//!
//! The type is re-exported as [`crate::devices::Television`] and as
//! [`crate::Television`].

use crate::error::DeviceError;
use crate::traits::{MediaControl, PowerControl, Sealed};

/// A television that combines a power backend and a media backend, and
/// implements [`PowerControl`] and [`MediaControl`].
///
/// `P` is the power backend, which holds the power state, and `M` is the media
/// backend, which holds the channel, the volume and the mute state. [`new`]
/// requires `P` to implement [`PowerControl`] and `M` to implement
/// [`MediaControl`], and it takes the power backend first.
///
/// The television adds no behavior of its own. Its [`turn_on`], [`turn_off`]
/// and [`is_on`] pass each call on to the power backend, and its
/// [`MediaControl`] methods other than [`toggle_mute`] pass each call on to the
/// media backend. Each method returns the result from its corresponding backend
/// method. [`toggle`] and [`reset`] are default methods of [`PowerControl`].
/// The television runs them on its own `is_on`, `turn_on` and `turn_off`, and
/// it does not call a `toggle` or a `reset` of the power backend.
/// [`toggle_mute`] is a default method of [`MediaControl`]. The television runs
/// it on its own `is_muted`, `mute` and `unmute`, and it does not call a
/// `toggle_mute` of the media backend.
///
/// Mute and volume are independent in both directions. The volume is the level
/// that the media backend holds, not a measure of how loud the sound is. A
/// volume of 0 is a level and is not the same as muted. Neither is a power
/// state: a television can be on while it is muted and while its volume is 0.
/// With the mock backends, every method that changes the volume keeps the mute
/// state, muting and unmuting keep the volume, muting twice leaves the sound
/// muted, and unmuting twice leaves it unmuted.
///
/// With the mock backends, every method that changes the power returns `Ok(())`
/// and keeps the channel, the volume and the mute state, and every method that
/// changes the channel, the volume or the mute state keeps the power state; see
/// [independent capabilities]. With [`MockMedia`], [`set_channel`] rejects
/// channel 0 and [`set_volume`] rejects every volume above 100, each with
/// [`DeviceError::InvalidInput`], and a rejected value leaves the channel, the
/// volume, the mute state and the power state as they were. The mock backend
/// enforces these limits. The limits have not been checked against a real
/// backend. See [devices] for what the devices have in common.
///
/// # Examples
///
/// With the mock backends, every method that changes the power keeps the
/// channel, the volume and the mute state, from either power state, with the
/// sound muted and not muted, and with a volume of 0 and of 30. Every method
/// that changes the channel, the volume or the mute state keeps the power
/// state, with the power off and with the power on, and each call changes the
/// channel, the volume or the mute state. Each call returns `Ok(())`:
///
/// ```
/// use ind_io::mock::{MockMedia, MockPower};
/// use ind_io::traits::{MediaControl, PowerControl};
/// use ind_io::{DeviceError, Television};
///
/// type Call =
///     fn(&mut Television<MockPower, MockMedia>) -> Result<(), DeviceError>;
///
/// let power_calls: [Call; 4] = [
///     Television::turn_on,
///     Television::turn_off,
///     Television::toggle,
///     Television::reset,
/// ];
/// let media_calls: [Call; 9] = [
///     Television::channel_up,
///     Television::channel_down,
///     |tv| tv.set_channel(12),
///     |tv| tv.set_volume(60),
///     Television::volume_up,
///     Television::volume_down,
///     Television::mute,
///     Television::unmute,
///     Television::toggle_mute,
/// ];
///
/// for call in power_calls {
///     for on in [false, true] {
///         for muted in [false, true] {
///             for volume in [0, 30] {
///                 let power = MockPower::with_state(on);
///                 let mut tv = Television::new(power, MockMedia::new());
///                 tv.set_channel(7)?;
///                 tv.set_volume(volume)?;
///                 if muted {
///                     tv.mute()?;
///                 } else {
///                     tv.unmute()?;
///                 }
///
///                 assert_eq!(call(&mut tv), Ok(()));
///                 assert_eq!(tv.channel(), 7);
///                 assert_eq!(tv.volume(), volume);
///                 assert_eq!(tv.is_muted(), muted);
///             }
///         }
///     }
/// }
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut tv = Television::new(power, MockMedia::new());
///     tv.set_channel(7)?;
///     tv.set_volume(30)?;
///     tv.unmute()?;
///
///     for call in media_calls {
///         let before = (tv.channel(), tv.volume(), tv.is_muted());
///         assert_eq!(call(&mut tv), Ok(()));
///         assert_ne!((tv.channel(), tv.volume(), tv.is_muted()), before);
///         assert_eq!(tv.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, every method that changes the volume keeps the mute
/// state, with the sound muted and not muted. The example runs `volume_up` from
/// every volume below 100, `volume_down` from every volume above 0 and
/// `set_volume` with every volume from 0 to 100, and each call changes the
/// volume. A volume of 0 does not mute the sound. Muting and unmuting keep the
/// volume, muting twice leaves the sound muted, and unmuting twice leaves it
/// unmuted. None of these calls changes the power state. Each call returns
/// `Ok(())`:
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
///         tv.set_volume(0)?;
///         if muted {
///             tv.mute()?;
///         } else {
///             tv.unmute()?;
///         }
///
///         for volume in 1..=100 {
///             assert_eq!(tv.volume_up(), Ok(()));
///             assert_eq!(tv.volume(), volume);
///             assert_eq!(tv.is_muted(), muted);
///             assert_eq!(tv.is_on(), on);
///         }
///         for volume in (0..100).rev() {
///             assert_eq!(tv.volume_down(), Ok(()));
///             assert_eq!(tv.volume(), volume);
///             assert_eq!(tv.is_muted(), muted);
///             assert_eq!(tv.is_on(), on);
///         }
///         for volume in (1..=100).chain([0]) {
///             assert_eq!(tv.set_volume(volume), Ok(()));
///             assert_eq!(tv.volume(), volume);
///             assert_eq!(tv.is_muted(), muted);
///             assert_eq!(tv.is_on(), on);
///         }
///     }
///
///     let power = MockPower::with_state(on);
///     let mut tv = Television::new(power, MockMedia::new());
///     tv.set_volume(30)?;
///
///     for _ in 0..2 {
///         assert_eq!(tv.mute(), Ok(()));
///         assert!(tv.is_muted());
///         assert_eq!(tv.volume(), 30);
///         assert_eq!(tv.is_on(), on);
///     }
///     for _ in 0..2 {
///         assert_eq!(tv.unmute(), Ok(()));
///         assert!(!tv.is_muted());
///         assert_eq!(tv.volume(), 30);
///         assert_eq!(tv.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// With the mock backends, a television rejects channel 0 and every volume
/// above 100, with the power off and with the power on. Each call returns
/// [`DeviceError::InvalidInput`], and a rejected value leaves the channel, the
/// volume, the mute state and the power state as they were:
///
/// ```
/// use ind_io::mock::{MockMedia, MockPower};
/// use ind_io::traits::{MediaControl, PowerControl};
/// use ind_io::{DeviceError, Television};
///
/// for on in [false, true] {
///     let power = MockPower::with_state(on);
///     let mut tv = Television::new(power, MockMedia::new());
///     tv.set_channel(47)?;
///     tv.set_volume(40)?;
///     tv.mute()?;
///
///     assert_eq!(tv.set_channel(0), Err(DeviceError::InvalidInput));
///     assert_eq!(tv.channel(), 47);
///     assert_eq!(tv.volume(), 40);
///     assert!(tv.is_muted());
///     assert_eq!(tv.is_on(), on);
///
///     for volume in 101..=u8::MAX {
///         let result = tv.set_volume(volume);
///         assert_eq!(result, Err(DeviceError::InvalidInput));
///         assert_eq!(tv.channel(), 47);
///         assert_eq!(tv.volume(), 40);
///         assert!(tv.is_muted());
///         assert_eq!(tv.is_on(), on);
///     }
/// }
/// # Ok::<(), ind_io::DeviceError>(())
/// ```
///
/// [`new`]: Television::new
/// [`PowerControl`]: crate::traits::PowerControl
/// [`MediaControl`]: crate::traits::MediaControl
/// [`turn_on`]: crate::traits::PowerControl::turn_on
/// [`turn_off`]: crate::traits::PowerControl::turn_off
/// [`is_on`]: crate::traits::PowerControl::is_on
/// [`toggle`]: crate::traits::PowerControl::toggle
/// [`reset`]: crate::traits::PowerControl::reset
/// [`toggle_mute`]: crate::traits::MediaControl::toggle_mute
/// [`set_channel`]: crate::traits::MediaControl::set_channel
/// [`set_volume`]: crate::traits::MediaControl::set_volume
/// [`MockMedia`]: crate::mock::MockMedia
/// [`DeviceError::InvalidInput`]: crate::DeviceError::InvalidInput
/// [independent capabilities]: crate::traits#independent-capabilities
/// [devices]: crate::devices
#[derive(Debug, Clone)]
pub struct Television<P, M> {
    power: P,
    media: M,
}

impl<P: PowerControl, M: MediaControl> Television<P, M> {
    /// Creates a television from a power backend and a media backend.
    ///
    /// The television starts in the state of its backends: `new` does not
    /// change either of them.
    ///
    /// # Examples
    ///
    /// With the mock backends, this television is built from a power backend
    /// that is on and a media backend that is at channel 7, at a volume of 30
    /// and muted, and it starts on in that state:
    ///
    /// ```
    /// use ind_io::mock::{MockMedia, MockPower};
    /// use ind_io::traits::{MediaControl, PowerControl};
    /// use ind_io::Television;
    ///
    /// let mut mock_media = MockMedia::new();
    /// mock_media.set_channel(7)?;
    /// mock_media.set_volume(30)?;
    /// mock_media.mute()?;
    ///
    /// let tv = Television::new(MockPower::with_state(true), mock_media);
    /// assert!(tv.is_on());
    /// assert_eq!(tv.channel(), 7);
    /// assert_eq!(tv.volume(), 30);
    /// assert!(tv.is_muted());
    /// # Ok::<(), ind_io::DeviceError>(())
    /// ```
    pub fn new(power: P, media: M) -> Self {
        Self { power, media }
    }
}

impl<P, M> Sealed for Television<P, M> {}

impl<P: PowerControl, M> PowerControl for Television<P, M> {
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

impl<P, M: MediaControl> MediaControl for Television<P, M> {
    fn channel_up(&mut self) -> Result<(), DeviceError> {
        self.media.channel_up()
    }
    fn channel_down(&mut self) -> Result<(), DeviceError> {
        self.media.channel_down()
    }

    fn set_channel(&mut self, channel: u32) -> Result<(), DeviceError> {
        self.media.set_channel(channel)
    }

    fn set_volume(&mut self, volume: u8) -> Result<(), DeviceError> {
        self.media.set_volume(volume)
    }

    fn volume_up(&mut self) -> Result<(), DeviceError> {
        self.media.volume_up()
    }

    fn volume_down(&mut self) -> Result<(), DeviceError> {
        self.media.volume_down()
    }

    fn mute(&mut self) -> Result<(), DeviceError> {
        self.media.mute()
    }

    fn unmute(&mut self) -> Result<(), DeviceError> {
        self.media.unmute()
    }

    fn is_muted(&self) -> bool {
        self.media.is_muted()
    }

    fn channel(&self) -> u32 {
        self.media.channel()
    }

    fn volume(&self) -> u8 {
        self.media.volume()
    }
}
