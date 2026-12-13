# Changelog

All notable changes to this project are documented in this file. The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-13

### Added

- `perf-bisect` command that times commands in two source trees, alternating between them, and reports the Hodges-Lehmann estimate of the relative change with a 95% Mann-Whitney confidence interval.
- A regression is reported only when the interval lies above zero and the estimate reaches `--threshold`.
- Exit status 0 for no regression, 1 for a regression and 2 for errors.
- GitHub Action that benchmarks the base and head of a pull request, keeps one results comment up to date and fails the job on a regression.

[Unreleased]: https://github.com/JunLovin/perf-bisect/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/JunLovin/perf-bisect/releases/tag/v0.1.0
