#[path = "support/transfer.rs"]
pub mod transfer;
use std::{path::Path, process::Command};
use transfer::*;
use vonk_recording::{store::*, stream::*};

fn reopen(path: &Path, head: u64) {
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "reopened_game", "--nocapture"])
        .env("VONK_PARITY_DB", path)
        .env("VONK_PARITY_HEAD", head.to_string())
        .output()
        .unwrap();
    assert!(child.status.success(), "{child:?}");
    assert!(
        String::from_utf8_lossy(&child.stdout).contains(&format!("verified head {head}")),
        "{child:?}"
    );
}

#[test]
fn reopened_game() {
    let Some(path) = std::env::var_os("VONK_PARITY_DB") else {
        return;
    };
    let head = std::env::var("VONK_PARITY_HEAD").unwrap().parse().unwrap();
    let s = open_store(
        StoreConfig::Sqlite {
            path: path.into(),
            mode: OpenMode::OpenExisting,
        },
        Limits::default(),
    )
    .unwrap();
    verify(&*s, Revision(head)).unwrap();
    println!("verified head {head}");
}

#[test]
fn memory_and_sqlite_exchange_both_save_kinds() {
    let mut canonical = None;
    for source in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let source_db = dir.path().join("source.db");
        let files = Files::new(dir.path());
        let live = write_run(
            create(source.then_some(source_db.as_path())).unwrap(),
            &files,
        )
        .unwrap();
        if source {
            reopen(&source_db, 5);
            std::fs::rename(&source_db, dir.path().join("offline.db")).unwrap();
            let child = Command::new(env!("CARGO"))
                .args([
                    "test",
                    "--locked",
                    "--offline",
                    "-p",
                    "vonk-recording",
                    "--no-default-features",
                    "--test",
                    "consumer",
                    "read_sqlite_export_without_sqlite",
                    "--",
                    "--exact",
                    "--nocapture",
                ])
                .env("VONK_SQLITE_EXPORT", dir.path())
                .output()
                .unwrap();
            assert!(child.status.success(), "{child:?}");
            assert!(
                String::from_utf8_lossy(&child.stdout).contains("verified memory import"),
                "{child:?}"
            );
        }
        let bytes = files.bytes().unwrap();
        assert_eq!(bytes, *canonical.get_or_insert_with(|| bytes.clone()));
        for destination in [false, true] {
            let db = dir.path().join("destination.db");
            let mut s = create(destination.then_some(db.as_path())).unwrap();
            restore_run(&mut *s, &files, &live).unwrap();
            drop(s);
            if destination {
                reopen(&db, 4);
            }
        }
    }
}
