# perf-bisect

[![CI](https://github.com/JunLovin/perf-bisect/actions/workflows/ci.yml/badge.svg)](https://github.com/JunLovin/perf-bisect/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

perf-bisect tells you whether a pull request made your code slower. It times your benchmarks on the base commit and on the pull request, alternating between the two, and reports a regression only when the slowdown is statistically significant and larger than a threshold you choose.

It runs as a GitHub Action that comments on the pull request, or as a command-line tool.

This is the comment it left on [#2](https://github.com/JunLovin/perf-bisect/pull/2), a pull request that doubles the work done by `examples/bench.sh`:

| Command | Base | Head | Change | 95% CI | Verdict |
|---|---|---|---|---|---|
| `sh examples/bench.sh` | 31.7 ms | 60.7 ms | +92.8% | +91.2% to +96.1% | regression |

## GitHub Action

```yaml
name: Benchmarks

on: pull_request

permissions:
  contents: read
  pull-requests: write

jobs:
  perf:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: JunLovin/perf-bisect@v0.1.0
        with:
          build: cargo build --release
          bench: |
            ./target/release/mytool parse fixtures/large.md
            ./target/release/mytool render fixtures/large.md
```

| Input | Default | Description |
|---|---|---|
| `bench` | required | Commands to time, one per line. Each one runs in both trees. |
| `build` | none | Build command, run in both trees before measuring. |
| `runs` | `30` | Measured runs per tree and command. |
| `threshold` | `5` | Smallest change worth flagging, in percent. |

The action checks out the base commit in a separate worktree, builds both trees and runs the benchmarks. It keeps a single comment on the pull request and edits it on every push, writes the same table to the job summary, and fails the job when it finds a regression. If you'd rather not fail the job, set `continue-on-error: true` on the step and read its `regression` output, which is `'true'` or `'false'`.

The action compiles perf-bisect with `cargo`, which GitHub-hosted Ubuntu and macOS runners already include.

## Command line

```sh
cargo install --git https://github.com/JunLovin/perf-bisect --tag v0.1.0
```

To compare your working tree against `main`:

```sh
git worktree add ../perf-base main
(cd ../perf-base && cargo build --release)
cargo build --release
perf-bisect --base ../perf-base --head . "./target/release/mytool parse fixtures/large.md"
```

The table goes to stdout and progress to stderr. The exit status is 0 when nothing regressed, 1 when something did, and 2 on errors, for example when a benchmark command fails. A failing command never counts as a timing.

```
Usage: perf-bisect --base <DIR> --head <DIR> [OPTIONS] <COMMAND>...

Options:
  --base <DIR>        Baseline tree, e.g. a git worktree of the PR's base commit
  --head <DIR>        Tree under test
  --runs <N>          Measured runs per tree and command [default: 30]
  --warmup <N>        Discarded runs per tree before measuring [default: 1]
  --threshold <PCT>   Smallest change worth flagging, in percent [default: 5]
  -h, --help          Print this help
  -V, --version       Print the version
```

## How it decides

Timings on a shared CI runner easily vary by 5 to 10 percent from one run to the next. A check that compares two averages either flags that noise or needs a threshold so high that it misses real regressions. perf-bisect handles noise in three ways.

It alternates between the trees and flips the order every round (base, head, head, base, and so on). Slow drift, such as thermal throttling or a busy neighbour on the runner, then affects both sides equally instead of whichever ran last.

It estimates the change with the [Hodges-Lehmann estimator](https://en.wikipedia.org/wiki/Hodges%E2%80%93Lehmann_estimator): the median of every pairwise difference between the head and base log-timings, which reads as a relative change. The 95% confidence interval comes from inverting the Mann-Whitney test. Neither assumes the timings are normally distributed, and a few outlier runs can't drag them around the way they drag a mean. There is no resampling either, so the same timings always produce the same verdict.

A regression has to meet two conditions: the interval must lie entirely above zero, and the estimate must reach the threshold. The first rules out noise. The second rules out changes that are real but too small to matter.

The test suite checks these claims. In 1,000 simulated comparisons with no real difference, 5.1% are flagged as significant, in line with the 5% a 95% interval allows. With 5% noise and 30 runs per side, a 5% slowdown is detected 94% of the time.

## Limitations

- Commands run through `sh`, so perf-bisect works on Linux and macOS but not on Windows.
- Each run includes starting `sh`, which takes around a millisecond on Linux and more on macOS. For benchmarks shorter than roughly 10 ms, that overhead dilutes the relative change, so make the command do more work.
- The interval uses the normal approximation of the Mann-Whitney statistic, which is accurate from about 10 runs per side. The default is 30, and fewer than 4 is rejected.
- Pull requests from forks get a read-only token, so the action can't comment on them. It logs a warning and the results stay in the job summary. Don't switch the workflow to `pull_request_target` to get around this, because it would run the fork's code with write access to your repository.
- A benchmark command added in the pull request doesn't exist in the base tree yet, so that run fails with exit status 2.

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

perf-bisect has no dependencies. Every pull request to this repository also runs the action on itself against `examples/bench.sh`. See [CONTRIBUTING.md](CONTRIBUTING.md) for more.

## How it was built

I built perf-bisect with [Claude Code](https://claude.com/claude-code). The simulated comparisons in [How it decides](#how-it-decides) are how I check its verdicts.

## License

[MIT](LICENSE)
