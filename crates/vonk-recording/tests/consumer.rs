#[path = "support/transfer.rs"]
pub mod transfer;
use transfer::*;
use vonk_recording::{store::*, stream::Revision};

#[test]
fn selected_backend_runs_the_same_public_game_loop() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join("consumer.db");
    let files = Files::new(dir.path());
    let live = write_run(create(None).unwrap(), &files).unwrap();
    let mut memory = create(None).unwrap();
    restore_run(&mut *memory, &files, &live).unwrap();
    let result = create(Some(&db));
    if cfg!(feature = "sqlite") {
        assert_eq!(live, write_run(result.unwrap(), &files).unwrap());
        let reopened = open_store(
            StoreConfig::Sqlite {
                path: db,
                mode: OpenMode::OpenExisting,
            },
            Limits::default(),
        )
        .unwrap();
        assert_eq!(live, verify(&*reopened, Revision(5)).unwrap());
    } else {
        let err = result.err().unwrap();
        assert_eq!(
            err.downcast_ref::<StoreError>(),
            Some(&StoreError::BackendUnavailable)
        );
        assert!(!db.exists());
    }
    let guide = include_str!("../README.md");
    for (feature, backend) in [
        ("--no-default-features", "memory"),
        ("--features sqlite", "sqlite"),
    ] {
        assert!(
            guide.contains(&format!(
                "cargo run --locked -p vonk-recording {feature} --example save_load -- {backend}"
            )),
            "missing {backend} save instructions"
        );
    }
}

#[cfg(not(feature = "sqlite"))]
#[test]
fn read_sqlite_export_without_sqlite() {
    let Some(path) = std::env::var_os("VONK_SQLITE_EXPORT") else {
        return;
    };
    let files = Files::new(std::path::Path::new(&path));
    let mut store = create(None).unwrap();
    import_files(&mut *store, &files).unwrap();
    println!("verified memory import");
}
