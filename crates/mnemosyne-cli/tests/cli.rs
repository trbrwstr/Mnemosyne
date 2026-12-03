use std::process::Command;

#[test]
fn version_is_available() {
    let result = Command::new(env!("CARGO_BIN_EXE_mnemosyne"))
        .arg("--version")
        .output()
        .expect("run version");
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("Mnemosyne"));
}

#[test]
fn unsupported_command_fails() {
    let result = Command::new(env!("CARGO_BIN_EXE_mnemosyne"))
        .arg("import")
        .output()
        .expect("run unsupported command");
    assert_eq!(result.status.code(), Some(2));
}
