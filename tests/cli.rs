#[cfg(unix)]
#[test]
fn cli_resolves_absolute_link() {
    use std::fs;
    use std::os::unix::fs::symlink;
    use std::process::Command;

    let dir = std::env::temp_dir().join(format!("schain-cli-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let real = dir.join("real.txt");
    fs::write(&real, b"x").unwrap();
    let link = dir.join("link");
    symlink(&real, &link).unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_schain"))
        .arg(&link)
        .output()
        .unwrap();
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), real.display().to_string());
    let _ = fs::remove_dir_all(&dir);
}
