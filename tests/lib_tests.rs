// Guards ADR-0003: the crate root has no capability trait, no mock backend and
// no `prelude` module.
//
// `root` holds everything that the crate root exports. `other` defines the
// twelve names of those traits and mock backends and a `prelude` module. Both
// are imported with `*`, so if the crate root exports a type, a trait or a
// module with one of those names, the use of the name below is ambiguous
// (E0659) and the file does not compile. A re-export under another name is
// not caught.

#[allow(dead_code)]
mod other {
    pub struct PowerControl;
    pub struct SpeedControl;
    pub struct LightControl;
    pub struct PositionControl;
    pub struct MediaControl;
    pub struct ClimateControl;

    pub struct MockPower;
    pub struct MockSpeed;
    pub struct MockLight;
    pub struct MockPosition;
    pub struct MockMedia;
    pub struct MockClimate;

    pub mod prelude {
        pub struct Marker;
    }
}

mod root {
    pub use ind_io::*;
}

use other::*;
use root::*;

#[test]
fn the_crate_root_has_no_trait_no_mock_backend_and_no_prelude() {
    // `DeviceError` is exported by the crate root. This line does not compile
    // if the module `root` is empty.
    let _: Option<DeviceError> = None;

    let _: Option<PowerControl> = None;
    let _: Option<SpeedControl> = None;
    let _: Option<LightControl> = None;
    let _: Option<PositionControl> = None;
    let _: Option<MediaControl> = None;
    let _: Option<ClimateControl> = None;

    let _: Option<MockPower> = None;
    let _: Option<MockSpeed> = None;
    let _: Option<MockLight> = None;
    let _: Option<MockPosition> = None;
    let _: Option<MockMedia> = None;
    let _: Option<MockClimate> = None;

    let _: Option<prelude::Marker> = None;
}
