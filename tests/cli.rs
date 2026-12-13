#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn tree(name: &str, script: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("perf-bisect-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bench.sh"), script).unwrap();
    dir
}

fn perf_bisect(base: &Path, head: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_perf-bisect"))
        .args(["--runs", "5", "--warmup", "0", "--base"])
        .arg(base)
        .arg("--head")
        .arg(head)
        .arg("sh bench.sh")
        .output()
        .unwrap()
}

#[test]
fn slower_head_exits_with_1() {
    let out = perf_bisect(&tree("fast", "sleep 0.01\n"), &tree("slow", "sleep 0.05\n"));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}");
    assert!(stdout.contains("| regression |"), "{stdout}");
}

#[test]
fn failing_command_exits_with_2() {
    let out = perf_bisect(&tree("ok", "true\n"), &tree("broken", "exit 3\n"));
    assert_eq!(out.status.code(), Some(2));
}
