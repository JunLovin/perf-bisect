mod stats;

use stats::{Change, Verdict};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Instant;

const USAGE: &str = "\
Flag statistically significant performance regressions between two source trees.

Usage: perf-bisect --base <DIR> --head <DIR> [OPTIONS] <COMMAND>...

Each COMMAND runs through `sh -c` in both trees, alternating between them.
Results are printed to stdout as a Markdown table.

Options:
  --base <DIR>        Baseline tree, e.g. a git worktree of the PR's base commit
  --head <DIR>        Tree under test
  --runs <N>          Measured runs per tree and command [default: 30]
  --warmup <N>        Discarded runs per tree before measuring [default: 1]
  --threshold <PCT>   Smallest change worth flagging, in percent [default: 5]
  -h, --help          Print this help
  -V, --version       Print the version

Exit status: 0 no regression, 1 regression found, 2 error.";

struct Args {
    base: PathBuf,
    head: PathBuf,
    runs: usize,
    warmup: usize,
    threshold_percent: f64,
    commands: Vec<String>,
}

fn main() -> ExitCode {
    match run() {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::from(1),
        Err(e) => {
            eprintln!("perf-bisect: {e}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<bool, String> {
    let args = parse_args()?;
    let mut rows = Vec::new();
    for cmd in &args.commands {
        eprintln!("measuring `{cmd}` ({} runs per tree)", args.runs);
        let (mut base, mut head) = measure(cmd, &args)?;
        let change = stats::compare(&base, &head)
            .ok_or("too few runs for a 95% confidence interval; use --runs 4 or more")?;
        base.sort_by(f64::total_cmp);
        head.sort_by(f64::total_cmp);
        rows.push((cmd, stats::median(&base), stats::median(&head), change));
    }

    println!("| Command | Base | Head | Change | 95% CI | Verdict |");
    println!("|---|---|---|---|---|---|");
    let mut regressed = false;
    for (cmd, base, head, change) in rows {
        let Change {
            estimate,
            low,
            high,
        } = change;
        let verdict = match change.verdict(args.threshold_percent / 100.0) {
            Verdict::Regression => {
                regressed = true;
                "regression"
            }
            Verdict::Improvement => "improvement",
            Verdict::NoChange => "no change",
        };
        println!(
            "| `{}` | {} | {} | {} | {} to {} | {verdict} |",
            cmd.replace('|', "\\|"),
            duration(base),
            duration(head),
            percent(estimate),
            percent(low),
            percent(high),
        );
    }
    println!(
        "\n{} runs per tree, threshold {}%.",
        args.runs, args.threshold_percent
    );
    Ok(regressed)
}

fn parse_args() -> Result<Args, String> {
    let mut args = std::env::args().skip(1);
    let (mut base, mut head, mut commands) = (None, None, Vec::new());
    let (mut runs, mut warmup, mut threshold_percent) = (30, 1, 5.0);

    while let Some(arg) = args.next() {
        let mut value = |flag: &str| args.next().ok_or(format!("{flag} needs a value"));
        match arg.as_str() {
            "--base" => base = Some(PathBuf::from(value("--base")?)),
            "--head" => head = Some(PathBuf::from(value("--head")?)),
            "--runs" => runs = number("--runs", value("--runs")?)?,
            "--warmup" => warmup = number("--warmup", value("--warmup")?)?,
            "--threshold" => threshold_percent = number("--threshold", value("--threshold")?)?,
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("perf-bisect {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option {flag}\n\n{USAGE}"))
            }
            _ => commands.push(arg),
        }
    }

    let base = base.ok_or(format!("--base is required\n\n{USAGE}"))?;
    let head = head.ok_or(format!("--head is required\n\n{USAGE}"))?;
    for dir in [&base, &head] {
        if !dir.is_dir() {
            return Err(format!("{} is not a directory", dir.display()));
        }
    }
    if commands.is_empty() {
        return Err(format!("no commands to measure\n\n{USAGE}"));
    }
    if !(0.0..).contains(&threshold_percent) {
        return Err("--threshold must be zero or positive".into());
    }
    Ok(Args {
        base,
        head,
        runs,
        warmup,
        threshold_percent,
        commands,
    })
}

fn number<T: std::str::FromStr>(flag: &str, value: String) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("{flag}: {value:?} is not a valid number"))
}

fn measure(cmd: &str, args: &Args) -> Result<(Vec<f64>, Vec<f64>), String> {
    for _ in 0..args.warmup {
        time(cmd, &args.base)?;
        time(cmd, &args.head)?;
    }
    let mut base = Vec::with_capacity(args.runs);
    let mut head = Vec::with_capacity(args.runs);
    for round in 0..args.runs {
        if round % 2 == 0 {
            base.push(time(cmd, &args.base)?);
            head.push(time(cmd, &args.head)?);
        } else {
            head.push(time(cmd, &args.head)?);
            base.push(time(cmd, &args.base)?);
        }
    }
    Ok((base, head))
}

fn time(cmd: &str, dir: &Path) -> Result<f64, String> {
    let start = Instant::now();
    let status = Command::new("sh")
        .args(["-c", cmd])
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("cannot run `{cmd}`: {e}"))?;
    let elapsed = start.elapsed().as_secs_f64();
    if !status.success() {
        return Err(format!(
            "`{cmd}` failed in {} ({status}); run it there by hand to see its output",
            dir.display()
        ));
    }
    Ok(elapsed)
}

fn duration(secs: f64) -> String {
    match secs {
        s if s >= 1.0 => format!("{s:.2} s"),
        s if s >= 1e-3 => format!("{:.1} ms", s * 1e3),
        s => format!("{:.0} µs", s * 1e6),
    }
}

fn percent(fraction: f64) -> String {
    format!("{:+.1}%", fraction * 100.0)
}
