# Contributing

Thanks for taking the time to contribute. Bug reports, fixes and ideas are all welcome.

## Before you start

For anything bigger than a small fix, please open an issue first so we can agree on the approach before you spend time on it. Security problems go through [SECURITY.md](SECURITY.md), not public issues.

## Setup

You need Rust 1.87 or newer and a POSIX shell, so Linux or macOS.

```sh
git clone https://github.com/JunLovin/perf-bisect
cd perf-bisect
cargo test
```

## Checks

CI runs these on Linux and macOS, and runs the tests on Rust 1.87 too. Please run them before opening a pull request:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Where things live

| Path | Contents |
|---|---|
| `src/stats.rs` | The estimator, the confidence interval and the verdict. Pure functions, no I/O. |
| `src/main.rs` | Argument parsing, running and timing commands, printing the table. |
| `tests/cli.rs` | End-to-end tests for the exit codes the action relies on. |
| `action.yml` | The GitHub Action. |
| `examples/bench.sh` | The workload the self-test workflow benchmarks on every pull request. |

## Guidelines

- Avoid adding dependencies unless one removes a lot of code. The action compiles perf-bisect on every run, so build time is something users wait for.
- Changes to `src/stats.rs` need tests. The statistical tests use fixed seeds and are deterministic, so if one starts failing, the change altered the statistics. Don't loosen a bound to make it pass without explaining why in the pull request.
- Exit codes 0, 1 and 2 are a public contract. The action and other people's scripts depend on them.

## Commits and pull requests

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `test:`, `ci:`, `refactor:`, `chore:`). Write the subject in the imperative and use the body to explain why.

Pull requests are squash-merged. For changes users will notice, add an entry under "Unreleased" in [CHANGELOG.md](CHANGELOG.md).

The self-test workflow comments perf-bisect's results on your pull request. It benchmarks `examples/bench.sh`, so it reports "no change" unless you edit that file.

## Code of conduct

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md). By taking part, you agree to uphold it.
