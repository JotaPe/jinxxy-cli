use std::process::Command;

#[test]
fn help_displays_available_commands() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("--help")
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("cargo dist"));
}

#[test]
fn extra_arguments_are_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["--help", "unexpected"])
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Only one argument is supported."));
}
