use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn timing_summary_after_success() {
    check_timing_summary(0, false);
}

#[test]
fn timing_summary_after_failure() {
    check_timing_summary(7, true);
}

fn check_timing_summary(exit_code: i32, disable_tui: bool) {
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("01-work.sh");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\ni=0\nwhile [ \"$i\" -lt 100000 ]; do i=$((i+1)); done\nsleep 0.1\nexit {exit_code}\n"
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    let mut command = Command::new(env!("CARGO_BIN_EXE_tickbox"));
    command.current_dir(dir.path()).arg("--dir").arg(dir.path());
    if disable_tui {
        command.arg("--disable-tui");
    }
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(i32::from(exit_code != 0)));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let lines: Vec<_> = stdout.lines().collect();
    assert_eq!(lines.iter().filter(|s| s.starts_with("Time:")).count(), 1);
    let summary = lines.last().unwrap();
    let fields: Vec<_> = summary.split(", ").collect();
    assert_eq!(fields.len(), 3, "{summary}");
    let seconds = |field: &str, prefix: &str| -> f64 {
        field
            .strip_prefix(prefix)
            .unwrap()
            .strip_suffix('s')
            .unwrap()
            .parse()
            .unwrap()
    };
    assert!(seconds(fields[0], "Time: wall ") >= 0.1);
    assert!(seconds(fields[1], "CPU self ") >= 0.0);
    assert!(seconds(fields[2], "CPU children ") > 0.0);
}
