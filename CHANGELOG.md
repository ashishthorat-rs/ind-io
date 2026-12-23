# Changelog

All notable changes to ind-io are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-23

### Added

- Six sealed capability traits in `ind_io::traits`: `PowerControl`, `SpeedControl`, `ClimateControl`, `MediaControl`, `LightControl` and `PositionControl`.
- Nine devices in `ind_io::devices` that combine backends and implement the capability traits: `Switch`, `Fan`, `Light`, `Television`, `AirConditioner`, `AirPurifier`, `Heater`, `Thermostat` and `Curtain`.
- Six in-memory mock backends in `ind_io::mock`: `MockPower`, `MockSpeed`, `MockClimate`, `MockMedia`, `MockLight` and `MockPosition`.
- The error type `DeviceError` and the enums `Speed`, `ClimateMode` and `SwingMode`.
- 17 example programs in four groups: `basic`, `advanced`, `hvac` and `mep`.
- A `no_std` library that uses only `core` and forbids `unsafe` code in its source.
- Rust 1.75.0 as the minimum supported Rust version (MSRV).

[Unreleased]: https://github.com/ashishthorat-rs/ind-io/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/ashishthorat-rs/ind-io/releases/tag/v0.1.0
