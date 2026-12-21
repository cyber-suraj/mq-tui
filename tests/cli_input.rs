use std::fs::{self, OpenOptions};
use std::io::Write;
use std::process::{Command, Stdio};

const INVALID_MARKDOWN: &[u8] = b"# Sample\n\xff\n";

#[test]
fn invalid_utf8_identifies_the_input_file() {
    let path = std::env::temp_dir().join(format!("mq-tui-invalid-utf8-{}.md", std::process::id()));
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap()
        .write_all(INVALID_MARKDOWN)
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_mq-tui"))
        .arg(&path)
        .output();
    fs::remove_file(&path).unwrap();
    let output = output.unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains(&path.display().to_string()), "{stderr}");
    assert!(stderr.contains("UTF-8"), "{stderr}");
}

#[test]
fn invalid_utf8_identifies_standard_input() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mq-tui"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(INVALID_MARKDOWN)
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains("standard input"), "{stderr}");
    assert!(stderr.contains("UTF-8"), "{stderr}");
}
