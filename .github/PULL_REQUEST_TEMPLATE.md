## Summary

<!--
Explain what the change does and why it is needed.
Refer only to files, decision records, issues, and commits that a reviewer can access in the repository, and to the source and license of third-party material.
Format the description so that each paragraph or list item has its own line.
Keep each pull request focused on one subject.
-->

## Verified locally

<!--
State which checks you ran, and do not claim checks that you did not run.
Delete the line of each check below that you did not run, and add a line for each further check that you ran.
When changing code, examples, or `Cargo.toml`, also run the example loop and the three additional checks listed in `Checks before you push` in `CONTRIBUTING.md`.
-->

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo test --all-features`
- `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features`

## Third-party material

<!--
If the pull request includes code or other material from a third party, tick the box and identify its source and applicable license below. Otherwise, write `None`.
Leave an empty line between the box and the text that you write, so that the rendered text does not become part of the box line.
Submit only contributions that you have the right to license under the terms that the section `License` of `CONTRIBUTING.md` states.
-->

- [ ] This pull request includes code or other material from a third party.
