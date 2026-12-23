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

// Keeps the lines of the example of `README.md` the same as those of the first
// example of the crate documentation in `src/lib.rs`. The README wraps the
// statements in `fn main`; the crate documentation hides the final `Ok` line.

const README: &str = include_str!("../README.md");
const LIB: &str = include_str!("../src/lib.rs");

/// The lines between the first line equal to `open` and the next fence.
/// `file` names the source of the lines in a failure message.
fn block<'a>(lines: &[&'a str], open: &str, file: &str) -> Vec<&'a str> {
    let start = lines
        .iter()
        .position(|l| *l == open)
        .unwrap_or_else(|| panic!("{file}: no line that equals {open}"))
        + 1;
    let len = lines[start..]
        .iter()
        .position(|l| *l == "```")
        .unwrap_or_else(|| panic!("{file}: a code block is not closed"));
    lines[start..start + len].to_vec()
}

#[test]
fn the_readme_example_is_the_first_example_of_the_crate_documentation() {
    let readme: Vec<&str> = README.lines().collect();
    let readme_block = block(&readme, "```rust", "README.md");

    // The crate documentation: the doc lines without the `//!` marker.
    let page: Vec<&str> = LIB
        .lines()
        .filter_map(|l| l.strip_prefix("//!"))
        .map(|l| l.strip_prefix(' ').unwrap_or(l))
        .collect();
    assert_eq!(
        page.iter().find(|l| l.starts_with("```")),
        Some(&"```"),
        "src/lib.rs: the first code block of the crate documentation has a label"
    );
    let page_block = block(&page, "```", "src/lib.rs");

    let main = readme_block
        .iter()
        .position(|l| *l == "fn main() -> Result<(), DeviceError> {")
        .expect("the README example has no fn main");
    let (items, rest) = readme_block.split_at(main);
    let (end, body) = rest[1..].split_last().expect("empty main");
    assert_eq!(*end, "}", "README.md: the example does not end with main");
    let (ok, body) = body.split_last().expect("empty main");
    assert_eq!(
        *ok, "    Ok(())",
        "README.md: main does not end with Ok(())"
    );

    let mut expected: Vec<String> = items.iter().map(|l| l.to_string()).collect();
    expected.extend(
        body.iter()
            .map(|l| l.strip_prefix("    ").unwrap_or(l).to_string()),
    );
    expected.push("# Ok::<(), ind_io::DeviceError>(())".to_string());

    let page_block: Vec<String> = page_block.iter().map(|l| l.to_string()).collect();
    assert_eq!(
        page_block, expected,
        "the README example differs from the crate documentation"
    );
}
