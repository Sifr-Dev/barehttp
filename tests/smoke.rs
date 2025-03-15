use std::process::Command;

#[test]
fn version_flag_prints() {
    let out = Command::new(env!("CARGO_BIN_EXE_barehttp")).arg("--version").output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("0.1.0-proto"));
}
