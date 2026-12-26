#[path = "../tests/support/transfer.rs"]
pub mod transfer;
use transfer::*;
use vonk_recording::{store::*, stream::Revision};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let sqlite = match std::env::args().nth(1).as_deref() {
        Some("memory") => false,
        Some("sqlite") => true,
        _ => return Err("select memory or sqlite".into()),
    };
    let path = dir.path().join("source.db");
    let files = Files::new(dir.path());
    let live = write_run(create(sqlite.then_some(path.as_path()))?, &files)?;
    if sqlite {
        let db = open_store(
            StoreConfig::Sqlite {
                path,
                mode: OpenMode::OpenExisting,
            },
            Limits::default(),
        )?;
        assert_eq!(verify(db.as_ref(), Revision(5))?, live);
    }
    let destination = dir.path().join("import.db");
    let mut s = create(sqlite.then_some(destination.as_path()))?;
    restore_run(s.as_mut(), &files, &live)?;
    println!("S1: 18 HP. R4: 0 HP, one death, one timer. Corrected branch: 13 HP.");
    Ok(())
}
