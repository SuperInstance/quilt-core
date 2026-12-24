# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-24

### Added

- Initial crates.io release.
- `Cell` trait — VIEW / EFFECT / TICK / FORGET on a reactive unit.
  Object-safe (uses `&mut dyn FnMut` for effect callbacks).
- `Fabric` trait — BIND / LINK plus bulk operations on a substrate.
  Associated types `Cell` and `Id` allow any substrate-specific cell
  and identifier types.
- `CellId` trait — blanket impl over `Clone + Eq + Hash + Debug`.
- `SimpleFabric<V>` — reference in-memory substrate for tests and
  for substrate authors to diff against.
- 8 unit tests + 1 doctest.

[0.1.0]: https://github.com/SuperInstance/quilt-core/releases/tag/v0.1.0
