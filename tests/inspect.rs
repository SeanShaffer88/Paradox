use paradox_replay::{recorder::Recorder, EventKind};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn inspect_reports_only_metadata_and_does_not_read_stdin() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "paradox-inspect-{}-{stamp}.trace",
        std::process::id()
    ));
    let mut trace = Recorder::create(&path).unwrap();
    trace.record(EventKind::User, b"private contents").unwrap();
    trace.finish().unwrap();
    let run = || {
        Command::new(env!("CARGO_BIN_EXE_paradox"))
            .args(["inspect", "--trace"])
            .arg(&path)
            .output()
            .unwrap()
    };
    let ok = run();
    std::fs::write(&path, b"corrupt").unwrap();
    let invalid = run();
    std::fs::remove_file(&path).unwrap();
    assert!(ok.status.success(), "{:?}", ok.stderr);
    assert_eq!(
        String::from_utf8(ok.stdout).unwrap().trim(),
        r#"{"event_count":1,"events":[{"sequence":0,"kind":"user","bytes":16}]}"#
    );
    assert!(!invalid.status.success());
    assert!(invalid.stdout.is_empty());
}
