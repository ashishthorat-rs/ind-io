# Contributing to ind-io

`ind-io` is capability-based device control for IoT and building automation, with `no_std` traits and in-memory mock backends. Contributions of all sizes are welcome, including bug reports, documentation improvements, tests, examples, and code.

This guide explains how to prepare your development environment, validate changes, write commits, and submit pull requests. It also documents the engineering conventions and architectural requirements that contributors must follow when changing the crate.

The project's identity and positioning are defined in [`docs/NAME-AND-POSITIONING.md`](https://github.com/ashishthorat-rs/ind-io/blob/main/docs/NAME-AND-POSITIONING.md). Read its wording policy before changing how the project is described, including in crate documentation and the README.

## Before you start

Before making a contribution:

- **Read the crate documentation.** Run `cargo doc --no-deps --open` to build and open it in your browser. The crate documentation explains how the capability traits, devices, and mock backends fit together.
- **Check existing issues and discussions.** Look for related work before starting a change.
- **Discuss larger changes first.** Open an issue before implementing a new capability, device, backend, or other substantial change. Explain the problem, the proposed change, and its intended scope. Small fixes and documentation corrections generally do not require an issue.
- **Read relevant decision records.** Review the records in [`docs/decisions`](https://github.com/ashishthorat-rs/ind-io/tree/main/docs/decisions) that apply to the area you intend to change (see [Decision records](#decision-records)).

### Reporting a bug

Do not report a security vulnerability in an issue. Report it privately, as described in [`SECURITY.md`](SECURITY.md).

A useful bug report should include:

- A clear description of the problem and the behavior you expected.
- Steps to reproduce the problem.
- A minimal example, where practical.
- The Rust toolchain version and relevant environment details.
- Any relevant error messages or test output.

Check existing issues before opening a new one to avoid duplicate reports.

## Project layout

The repository is organized as follows:

- `src/lib.rs` contains the crate-level documentation and root re-exports.
- `src/error.rs` defines `DeviceError`.
- `src/types.rs` defines `Speed`, `ClimateMode`, and `SwingMode`.
- `src/traits/` contains the six capability traits.
- `src/mock/` contains the in-memory mock backends.
- `src/devices/` contains the nine device types.
- `tests/` contains integration tests, with one test file for each source file that has corresponding integration tests.
- `examples/` contains example programs organized into the `basic`, `advanced`, `hvac`, and `mep` groups.
- `docs/` contains the project positioning document and architectural decision records.
- `.github/workflows/ci.yml` defines the continuous integration checks.

## Setting up

### Install Rust

Install Rust using [rustup](https://rustup.rs).

The project checks the stable toolchain, the minimum supported Rust version (MSRV) 1.75.0, and the `thumbv6m-none-eabi` target. One more check uses a pinned nightly toolchain: see [Check the error codes of `compile_fail` doctests](#check-the-error-codes-of-compile_fail-doctests).

Install the required toolchains, components, and target:

```sh
rustup toolchain install stable
rustup toolchain install 1.75.0
rustup toolchain install nightly-2026-12-22 --profile minimal  # only to check compile_fail error codes
rustup component add rustfmt clippy --toolchain stable
rustup target add thumbv6m-none-eabi --toolchain stable
```

### Fork and clone the repository

Fork the repository on GitHub, clone your fork, and configure the project repository as the `upstream` remote:

```sh
git clone https://github.com/<your-name>/ind-io.git
cd ind-io
git remote add upstream https://github.com/ashishthorat-rs/ind-io.git
```

Your fork should be configured as `origin`, and the project repository as `upstream`.

### Verify your setup

Run the test suite before making changes:

```sh
cargo test --all-features
```

This confirms that your development environment can build and test the crate.

## Checks before you push

CI runs on every push to `main` and on every pull request to `main`. All seven CI jobs must pass.

Run the following four checks before pushing your changes. Each command must complete successfully.

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
```

These checks serve different purposes:

- **Formatting:** `cargo fmt --all -- --check` verifies formatting without modifying files. To apply formatting, run `cargo fmt --all`. CI job: `Format`.
- **Clippy:** checks all targets and features and treats warnings as errors. Clippy runs on the stable toolchain only (ADR-0001). CI job: `Clippy`.
- **Tests:** `cargo test --all-features` runs the unit tests, integration tests, and doctests (see [Tests](#tests)). It compiles examples but does not execute them. CI job: `Test (stable)`.
- **Rustdoc:** builds the documentation with warnings denied. Broken intra-doc links and malformed documentation can cause this command to fail. Keep `RUSTDOCFLAGS="-D warnings"` inline for this command rather than exporting it globally. This scopes the warning-denial setting to the documentation build. CI job: `Rustdoc`.

### Run all examples

CI also executes every registered example program in the `Test (stable)` job.

To run all examples locally, use a POSIX-compatible shell such as Bash:

```sh
for f in examples/*/*.rs; do
  cargo run --example "$(basename "$(dirname "$f")")_$(basename "$f" .rs)"
done
```

On Windows, use Git Bash or WSL for this command.

Run the loop whenever you change an example, code used by an example, or `Cargo.toml`.

### Check the MSRV and `no_std` compatibility

CI runs two additional checks for Rust 1.75.0 and one check for the `no_std` core:

```sh
cargo +1.75.0 check --all-features
cargo +1.75.0 test --all-features
cargo check --target thumbv6m-none-eabi --no-default-features
```

The first two commands correspond to the `MSRV (1.75.0)` job.

`Cargo.lock` is not committed (ADR-0001). Rust 1.75.0 cannot read lockfile format version 4. If the MSRV commands fail because a locally generated `Cargo.lock` uses that format, run them from a separate checkout without the lockfile. For example:

```sh
git worktree add ../ind-io-msrv HEAD
cd ../ind-io-msrv
```

Before creating the worktree, commit the changes you intend to validate and ensure your original working tree is clean. The new worktree contains the selected commit, not uncommitted changes from your original working directory.

The third command corresponds to the `no_std compile check` job. It uses the stable toolchain and verifies that the library compiles for a target without `std`. It does not build examples or link an executable. Tests run on the host (ADR-0002 and ADR-0011).

When changing code, examples, or `Cargo.toml`, also run the example loop and these three additional checks before opening a pull request.

### Check the error codes of `compile_fail` doctests

Some doctests are `compile_fail` blocks: code that must not compile. After the opening backticks of such a block, write `compile_fail,E0277`, with the code of the compiler error that the block must cause, and nothing else on the line. Stable `rustdoc` checks only that the block does not compile. The `Doctest error codes` job runs the documentation tests with `nightly-2026-12-22`, which also compares the code.

The job fails when a block states a wrong code or no code, or does not run. It also fails when its `rustdoc` does not compare codes. The job expects an exact number of `compile_fail` blocks, set as `COMPILE_FAIL_BLOCKS` in `.github/workflows/ci.yml`. A pull request that adds or removes a block changes that number.

When you add or change a `compile_fail` block, run the documentation tests with the same nightly:

```sh
rustup toolchain install nightly-2026-12-22 --profile minimal
cargo +nightly-2026-12-22 test --doc --all-features
```

To move to a newer nightly, change the date in `.github/workflows/ci.yml` and everywhere it appears in this file, in the same pull request.

### Validate every commit

Each commit should pass the four required checks independently.

To run those checks after every commit while rebasing your branch onto the latest `upstream/main`, use:

```sh
git fetch upstream
git rebase upstream/main --exec 'cargo fmt --all -- --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test --all-features && RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features'
```

The rebase stops when a commit fails a check.

Fix the problem, stage the changes, and amend the failing commit:

```sh
git add <files>
git commit --amend
```

The rebase does not automatically rerun the checks on the amended commit. Run the four checks again yourself, then continue the rebase:

```sh
git rebase --continue
```

## Commits

Keep commits focused: each commit should make one logical change and pass the four required checks independently. This keeps the history understandable and makes individual changes easier to review and bisect.

Pull requests are merged using **Rebase and merge**. Each commit in the pull request therefore becomes a separate commit on `main`. GitHub creates new commit hashes during this process. Commit signatures are not preserved on the resulting commits, regardless of whether the original commits were signed.

### Commit subject format

Use the following format:

```text
type(scope): summary
```

- **Type:** Use one of `feat`, `fix`, `docs`, `test`, `refactor`, `style`, `chore`, or `ci`.
- **Scope:** Identify the affected area, such as `traits`, `mock`, `devices`, `examples`, `error`, `types`, `lib`, or `adr`. A specific device or file can also be used. Omit the scope when the change has no single area.
- **Summary:** Begin with a lower-case imperative verb, such as `add`, `document`, or `correct`. Do not end the summary with a period.

Keep the complete subject within 72 columns.

Examples:

```text
docs(mock): document MockPower
feat(devices): add a new device
ci: run the example programs
```

### Commit body

After the subject, leave one blank line and explain what the commit changes and why.

- Use plain ASCII.
- Keep lines within 72 columns.
- Describe the actual change rather than repeating the subject.
- If you list validation commands, include only the commands you actually ran.

## Pull requests

Submit pull requests against the `main` branch of the project repository.

Follow this process:

1. **Update your local repository.** Fetch the latest project changes and create a branch from `upstream/main`:

   ```sh
   git fetch upstream
   git switch -c <type>/<short-name> upstream/main
   ```

   Use a descriptive branch name, such as `docs/contributing`.

2. **Make focused commits.** Keep each commit limited to one logical change and run the four required checks on every commit.

3. **Record user-visible changes.** If your change alters what users of the crate can see, such as its public API, its behavior, its minimum supported Rust version, or its Cargo features, add one line about it to `CHANGELOG.md` under `## [Unreleased]`, in the group that fits the change, for example `### Added`, `### Changed`, `### Fixed`, or `### Security`. Add that heading if it is missing. If a line under `## [Unreleased]` already covers the item that you change, update that line instead of adding a new one. Changes that only touch documentation, tests, or CI, and refactors that do not change behavior, need no entry.

4. **Push your branch.** Push it to your fork:

   ```sh
   git push -u origin <branch>
   ```

5. **Open a pull request.** Target `main` in the project repository. GitHub prefills the description with the pull request template, `.github/PULL_REQUEST_TEMPLATE.md`. Fill in its three sections: `Summary`, `Verified locally`, and `Third-party material`. Explain what the change does and why it is needed. State which checks you ran, and do not claim checks that you did not run.

6. **Keep the description self-contained.** Refer only to files, decision records, issues, and commits that a reviewer can access in the repository, and to the source and license of third-party material (see [License](#license)). Format the description so that each paragraph or list item has its own line.

7. **Address review feedback.** Make requested changes in focused commits, respond to review comments, and rerun the relevant checks.

8. **Wait for CI.** All seven CI jobs must pass before the pull request is merged:
   - `Test (stable)`
   - `MSRV (1.75.0)`
   - `no_std compile check`
   - `Clippy`
   - `Format`
   - `Rustdoc`
   - `Doctest error codes`

Keep each pull request focused on one subject. Submit a separate pull request for a correction to something that has already been merged.

If `main` has moved since you created your branch, fetch `upstream` and rebase your branch onto `upstream/main`.

If you rewrite commits that have already been pushed, update your fork using:

```sh
git push --force-with-lease
```

Do not use an unconditional force push.

## Decision records

Technical decisions are documented in [`docs/decisions`](https://github.com/ashishthorat-rs/ind-io/tree/main/docs/decisions). Each decision has a numbered record, such as `0001-msrv-and-lockfile-policy.md`.

Decision records cover technical decisions only. The project's identity and positioning are documented separately in `docs/NAME-AND-POSITIONING.md`.

Records 0001 through 0012 were written after the work they describe. The commit that added each record file shows when the record itself was written. The header fields give the date of the decision (`Date`) and the date on which it first appeared in the repository (`Recorded`).

### Stages

The records refer to stages of the project.

Stage 1 describes the current crate: capability traits, plain data types, devices composed from those traits, and in-memory mock backends (ADR-0002).

Later stages introduce real backends, beginning with the first real backend in Stage 2. Those implementations are not part of the current Stage 1 crate.

### Numbering

Records are numbered in the order of their decision `Date`.

When two decisions have the same `Date`, the earlier `Recorded` date determines the order. If both dates are also the same, the order in which the decisions were planned determines the numbering.

Once a record number has been committed, it is never reused or changed.

### Header fields

Decision records use the following header fields:

- **Status:** `Accepted` means the decision is supported by a language fact, tooling fact, or project policy. `Accepted (Provisional)` means evidence from real hardware, a real backend, or real users could change the decision. The record's `Evidence Still Missing` section identifies the outstanding evidence. A decision replaced by a later record is marked `Superseded by ADR-00NN`.
- **Date:** The date on which the decision was made. It never changes.
- **Recorded:** The date on which the decision first appeared in the repository, together with the commit that introduced it.
- **Amended:** Lists subsequent changes that refine the decision, with their dates. When a single commit made the change, the entry identifies that commit. A reversed decision requires a new record, and the previous record is marked as superseded. Omit this field when the decision has not been amended.
- **Stage:** Identifies the project stage to which the decision belongs.
- **Review Trigger:** Identifies the event or evidence that should cause the decision to be reconsidered.

### Adding a record

When adding a decision record:

1. Follow the structure of an existing record.
2. Include the header fields described above.
3. Include the sections `Context`, `Decision`, `Alternatives Considered`, `Consequences`, and `Evidence Still Missing`.
4. Assign the next available number.
5. Use a short, lower-case filename with words separated by hyphens, such as `00NN-short-title.md`.
6. Start the document with a title in the format `# ADR-00NN — Short title`, using an em dash (U+2014), as in the existing records.
7. Include the decision record in the same pull request as the change it documents.

## Adding a trait method

The capability traits define the public contract of `ind-io`.

The traits are currently sealed (ADR-0007). Therefore, code outside this crate cannot implement them, and adding a required method does not break an external implementation. However, changes can still affect callers, including callers using trait objects.

The mock backends and device types inside the crate must implement every newly added required method.

Adding a trait method is a public API decision. Before proposing one, evaluate the following requirements:

1. **Meaning.** The method must represent an operation belonging to the capability described by its trait. Each trait represents one independent capability, and no capability trait requires another (ADR-0005). A method describes what a device can do, not when it should do it. The crate does not provide control strategies. Application-level logic, such as the hysteresis demonstrated in `advanced_thermostat`, belongs to the application.

2. **Required or default.** Provide a default implementation only when its behavior is valid for every implementation of that capability. Do not introduce a default merely for convenience (ADR-0009).

3. **Dyn compatibility.** The method must be callable through a trait object, such as `&dyn Trait` or `&mut dyn Trait` (ADR-0009). If it cannot be made dyn-compatible, for example because it is generic or returns `Self`, exclude it using `where Self: Sized`. Explain in the pull request that the method is unavailable through trait objects. This is an intentional API decision.

4. **Independence.** An operation must change only the state of its own capability unless its documented contract explicitly states otherwise. Under the capability contract, power state is changed through `PowerControl` (ADR-0008).

5. **Getters and setters.** A getter returns a plain value from locally available state. An operation that can fail returns `Result<(), DeviceError>` (ADR-0006).

6. **Limits and errors.** Document the valid input range. An out-of-range value returns `DeviceError::InvalidInput` and leaves the state unchanged. A relative operation that reaches a defined limit does nothing and returns no error (ADR-0004).

7. **Tests.** Cover the method in the mock backend's unit tests and in the integration tests of every device that implements it. For a default method, also test the method through a trait object.

8. **Documentation.** Document the method and its behavior according to the requirements in [Documentation](#documentation).

9. **Decision record.** Record changes to the public contract in the `Amended` list of the decision record they refine, or introduce a new decision record when appropriate (see [Decision records](#decision-records)).

## Adding an example

Examples are executable programs located in `examples/<group>/<file>.rs`. The current groups are `basic`, `advanced`, `hvac`, and `mep`.

Follow these requirements when adding an example:

1. **Register it in `Cargo.toml`.** Cargo automatically discovers examples at `examples/<name>.rs`, but not files in group folders. Each grouped example must therefore have an explicit entry. Its name follows the `<group>_<file>` convention:

   ```toml
   [[example]]
   name = "basic_fan"
   path = "examples/basic/fan.rs"
   ```

2. **Run it using Cargo:**

   ```sh
   cargo run --example <group>_<file>
   ```

   For example:

   ```sh
   cargo run --example basic_fan
   ```

3. **Document it.** Start the source file with a `//!` header explaining what the example demonstrates and ending with the command used to run it, following the existing examples.

4. **Assert behavior.** Print the resulting state and assert it, so an unexpected behavior change causes the example to fail.

5. **Use mock backends.** Build every device in an example from mock backends. Examples require no hardware and must not make claims about safety, certification, or compliance. Any readings, thresholds, schedules, and other sample values are illustrative.

6. **Keep examples as `std` programs.** Examples may use `println!`, `Vec`, and other standard-library functionality. The library itself remains `no_std`.

7. **Execute the example.** `cargo test` compiles examples, and `cargo clippy --all-targets` checks them, but neither executes them. Run the new example individually and then execute all examples using the loop in [Checks before you push](#checks-before-you-push).

   Every grouped example must be registered in `Cargo.toml`. Otherwise, the example execution loop cannot invoke it, and CI validation will fail.

## Tests

The test organization follows ADR-0011.

Run the complete test suite with:

```sh
cargo test --all-features
```

The suite includes mock backend unit tests, integration tests, and doctests.

The `rust` code blocks of `README.md` are doctests too: `src/lib.rs` includes the README under `cfg(doctest)`, so `cargo test --all-features` compiles and runs them. Write each code block of the README between fences, and label each block that is not Rust, for example as `text` or `sh`, because rustdoc treats an indented block or a block without a label as Rust. The first `rust` block of the README must have the same lines as the first example of the crate documentation, except that the README wraps the statements in `fn main` where the crate documentation ends with a hidden `Ok` line. The test `the_readme_example_is_the_first_example_of_the_crate_documentation` in `tests/lib_tests.rs` compares the two.

Another doctest in `src/lib.rs` fails when `Speed`, `ClimateMode`, `SwingMode` or `DeviceError` loses `#[non_exhaustive]`. Add a new variant of one of these enums to its list in that doctest, or the doctest no longer notices the loss of the attribute. A new public type is not checked until it is added by hand: to the tests of the derived traits in `tests/lib_tests.rs` and, for a `#[non_exhaustive]` enum, to that doctest.

### Unit tests

The unit tests of each mock backend are located in its source file, inside a `#[cfg(test)] mod tests` module.

They verify the mock backend's contract, including:

- Initial state.
- Valid state transitions.
- Input limits.
- Error cases.
- State preservation when an operation fails.

One unit test does not belong to a mock: `src/traits/power.rs` tests the default `reset` of `PowerControl` with a test double that records the calls that change the power (ADR-0011).

### Integration tests

Integration tests are located in `tests/`, with one file for each source file that has corresponding integration tests. The naming convention is `<source-file>_tests.rs`.

For example:

- `tests/fan_tests.rs` tests `src/devices/fan.rs`.
- `tests/lib_tests.rs` tests `src/lib.rs`.

Integration tests must use the public API through `ind_io::...` and construct devices from mock backends.

The test of the README example is an exception: it reads `README.md` and `src/lib.rs` as text (ADR-0011). The tests of the derived traits in `tests/lib_tests.rs` construct no device: they name the public types in generic bounds (ADR-0011).

Device source files do not contain device unit tests.

### Test naming

Each test name should express one behavioral claim. For example:

```rust
reset_leaves_the_device_on_with_settings_unchanged
```

A failing test should make the broken behavior clear from its name.

### Test limitations

The current mock backends return errors only for input validation (`InvalidInput`). They do not support failure injection.

No type in the current crate returns `HardwareFailure`, `NotSupported`, or `Timeout`, so no current test can make a backend return them.

A test double that injects failures would need to implement a sealed capability trait. Such a test double must therefore live inside the crate. ADR-0011 defers this work until a backend produces these errors.

The current tests demonstrate that the contract is consistent across the mock backends and device types. They do not establish that a real hardware backend can satisfy the same contract.

## Documentation

Documentation is part of the public API and must remain accurate, complete, and consistent with the implementation.

Follow these requirements:

- **Review related documents together.** When the public API or an architectural decision changes, review `README.md`, the crate documentation, the decision records, and the implementation together. None may contradict another, although their wording and level of detail may differ.
- **Document public items.** Every public item must have a documentation comment. The crate uses `#![deny(missing_docs)]`, so a public item without documentation fails compilation.
- **Document verified behavior.** State what is true in the current implementation and can be established from the code, tests, or decision records. Do not make promises about future behavior. The only forward-looking statement belongs in the `Design direction` section of the crate documentation.
- **Avoid unsupported claims.** Do not claim hardware behavior, safety, certification, or compliance. The current crate provides mock backends only.
- **Keep decision references consistent.** Documentation comments refer to a `decision record` without including a record number or project stage.
- **Use doctests for verifiable behavior.** A behavior claim that can be asserted should be demonstrated by a doctest.
- **Handle fallible doctest calls correctly.** A doctest containing a call that can fail should use `?` rather than `unwrap` and end with:

  ```rust
  # Ok::<(), ind_io::DeviceError>(())
  ```

- **Assert rejection behavior.** A doctest demonstrating rejected input should compare the returned `Result` using `assert_eq!`.
- **Keep doctests focused.** Doctests should assert their results rather than print them.
- **Follow source conventions.** Files under `src/`, `tests/`, and `examples/` must contain ASCII only. Comment-only lines must not exceed 80 columns. Use American English spelling, such as `behavior`.
- **Validate documentation.** Build the documentation with warnings denied, using the command in [Checks before you push](#checks-before-you-push).

## Backends, features, and `unsafe`

Changes involving backends, Cargo features, dependencies, Rust compatibility, or unsafe code must follow the current architectural decisions.

### Backends

The capability traits are sealed (ADR-0007). Only types inside this crate can implement them, and a separate crate cannot currently provide a backend implementation.

The current crate does not provide real hardware backends. A new backend must be introduced inside this crate through a pull request and is subject to maintainer review.

Do not assume that a hardware implementation, protocol integration, or external backend is supported by the current architecture.

### Cargo features

The core of the crate is `no_std` and uses neither `alloc` nor `std` (ADR-0002).

The crate currently has no Cargo features.

Support for `alloc` or `std` may be introduced only through additive Cargo features that do not remove or weaken the `no_std` core. Cargo features are additive across the dependency graph, so a feature must not invalidate or change the guarantees of the `no_std` core (ADR-0002).

The feature layout is decided when the first backend that needs `alloc` or `std` is written (ADR-0002).

### Rust version and dependencies

The MSRV is Rust 1.75.0.

No code or dependency may require a language or standard-library feature newer than this version.

For example, `DeviceError` does not implement the `Error` trait because `core::error::Error` requires Rust 1.81.

Raising the MSRV requires an amendment to ADR-0001 that explains the reason.

The crate currently has no dependencies. Any proposed dependency must support Rust 1.75.0 because the MSRV CI job runs with `--all-features`.

A dependency included in the `--no-default-features` build must also support `no_std`, because CI checks the library on a target without `std` (ADR-0001 and ADR-0002).

### `unsafe`

The crate currently uses:

```rust
#![forbid(unsafe_code)]
```

Unsafe code is forbidden throughout the crate. Removing or weakening this restriction requires a new decision record (ADR-0010).

Do not introduce unsafe code or weaken this restriction without an approved architectural decision.

## License

`ind-io` is dual-licensed under either of the following licenses, at your option:

- Apache License, Version 2.0 ([`LICENSE-APACHE`](LICENSE-APACHE)).
- MIT license ([`LICENSE-MIT`](LICENSE-MIT)).

Submit only contributions that you have the right to license under the terms of both licenses above. If a contribution includes code or other material from a third party, identify its source and applicable license in the pull request.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
