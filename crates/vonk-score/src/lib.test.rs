use vonk_score::*;
#[test]
fn tied_scores_share_rank() {
    assert_eq!(rank(&[90, 50, 50, 30], Order::Lowest, 50), 2);
}
#[cfg(feature = "persistence")]
#[test]
fn lower_times_win_and_foreign_records_are_protected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("time");
    for time in [90, 50, 80] {
        record(&path, *b"TIME", Order::Lowest, time).unwrap();
    }
    assert_eq!(load(&path, *b"TIME").unwrap(), Some(50));
    assert!(record(&path, *b"BEST", Order::Highest, 100).is_err());
    assert_eq!(rank(&[90, 50, 50, 30], Order::Lowest, 50), 2);
}
