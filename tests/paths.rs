use std::{fs, process::Command};
#[test]
fn reject_directory_syntax_without_touching_data() {
    let dir = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_timemachine"))
            .current_dir(dir.path())
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    };
    let file = dir.path().join("draft");
    fs::write(&file, "original").unwrap();
    assert!(!run(&["save", "draft", "ignored"]));
    assert!(!dir.path().join(".timeline.db").exists());
    assert!(run(&["save", "./draft"]));
    fs::write(&file, "current").unwrap();
    for bad in ["draft/", "draft/.", "draft//"] {
        assert!(!run(&["restore", bad, "1"]));
        assert_eq!(fs::read_to_string(&file).unwrap(), "current");
    }
    assert!(run(&["restore", "draft", "1"]));
    assert_eq!(fs::read_to_string(file).unwrap(), "original");
}
