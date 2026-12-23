# Security policy

## Supported versions

Only the latest released version of `ind-io` is supported. A security fix is published as a new release, and earlier versions do not receive a patch.

The project follows Semantic Versioning, and a version below 1.0.0 may change its public API. A fix can therefore require an upgrade to a version with a different API.

## Reporting a vulnerability

Report a vulnerability privately. Do not describe it in a public issue, pull request, or discussion.

To report it, use the [private vulnerability report form](https://github.com/ashishthorat-rs/ind-io/security/advisories/new), or open the security tab of the repository on GitHub and click **Report a vulnerability**. A GitHub account is needed to submit the form.

If the form is not available, open an issue that asks for a private way to report the problem, and put no details of the vulnerability in it.

A report is easier to act on when it includes:

- The affected version of `ind-io`, or the commit.
- A description of the problem and its impact.
- Steps to reproduce the problem, with a minimal example where practical.
- The Rust toolchain version and the target.

Keep the details of the report private until the project publishes a security advisory for it, or until the maintainer says on GitHub that the report is not a vulnerability.

If it is unclear whether a problem is a vulnerability, report it privately. Report a problem that is not a vulnerability as a bug (see [Reporting a bug](CONTRIBUTING.md#reporting-a-bug)).

## What happens to a report

The maintainer reviews the report and communicates with the reporter privately on GitHub. The maintainer investigates a confirmed vulnerability and works on a fix. When a fix is available, it is published in a new release, and the project publishes a security advisory that names the affected and fixed versions. The advisory credits the reporter, unless the reporter asks not to be named. The fix is listed under `### Security` in `CHANGELOG.md`. If the maintainer decides that the report is not a vulnerability, the maintainer says so on GitHub, and the reporter may then report it as a bug.

The project sets no fixed time for a reply or for a fix.

## Scope

This policy covers the source code of the crate, the packages published from it, and the workflow files of the repository.

A vulnerability in a program that uses `ind-io`, or in hardware or firmware that such a program controls, is for the maintainers of that program, hardware, or firmware, unless the cause is in `ind-io` itself.

`ind-io` makes no claim of functional safety, certification, or compliance. This policy does not change that.
