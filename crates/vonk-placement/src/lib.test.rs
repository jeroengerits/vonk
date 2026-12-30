use vonk_placement::{Cell, PlacementError, PlacementIssue, QuarterTurn, preview};

#[test]
fn rejected_previews_do_not_affect_a_retry_on_the_same_board() {
    let check = |offsets: &[Cell]| {
        preview(
            offsets,
            (1, 0),
            QuarterTurn::One,
            |(x, _)| x >= 0,
            |(x, _)| x == 0,
            |(_, y)| y == 0,
        )
    };
    assert_eq!(check(&[]), Err(PlacementError::Empty));
    assert_eq!(
        check(&[(0, i32::MIN)]),
        Err(PlacementError::Overflow { index: 0 })
    );
    let mixed = check(&[(0, 0), (1, 1), (0, 2), (0, 2)]).unwrap();
    assert_eq!(
        mixed.issues,
        [
            PlacementIssue::Occupied((0, 1)),
            PlacementIssue::Restricted((0, 1)),
            PlacementIssue::OutOfBounds((-1, 0)),
            PlacementIssue::Duplicate((-1, 0)),
        ]
    );
    assert!(check(&[(0, 0)]).unwrap().issues.is_empty());
}

#[test]
fn placement_diagnostics_locate_the_failed_offset() {
    assert_eq!(PlacementError::Empty.to_string(), "empty footprint");
    assert_eq!(
        PlacementError::Overflow { index: 3 }.to_string(),
        "world coordinate overflow at offset 3"
    );
}

const FOOTPRINT: &[Cell] = &[(0, 0), (1, 0), (2, 0), (2, -1)];

#[test]
fn turns_about_the_anchor_preserve_offset_order() {
    for (turn, expected) in [
        (QuarterTurn::Zero, [(-3, 5), (-2, 5), (-1, 5), (-1, 4)]),
        (QuarterTurn::One, [(-3, 5), (-3, 6), (-3, 7), (-2, 7)]),
        (QuarterTurn::Two, [(-3, 5), (-4, 5), (-5, 5), (-5, 6)]),
        (QuarterTurn::Three, [(-3, 5), (-3, 4), (-3, 3), (-4, 3)]),
    ] {
        let result = preview(FOOTPRINT, (-3, 5), turn, |_| true, |_| false, |_| true).unwrap();
        assert_eq!(result.cells, expected);
        assert!(result.issues.is_empty());
    }
}

#[test]
fn moving_across_a_rectangular_board_distinguishes_blocker_hole_and_edge() {
    let mut board = [[false; 6]; 4];
    board[1][4] = true;
    let before = board;
    let place = |anchor| {
        preview(
            FOOTPRINT,
            anchor,
            QuarterTurn::Zero,
            |(x, y)| (0..6).contains(&x) && (0..4).contains(&y),
            |(x, y)| board[usize::try_from(y).unwrap()][usize::try_from(x).unwrap()],
            |_| true,
        )
        .unwrap()
    };
    assert_eq!(place((2, 2)).issues, [PlacementIssue::Occupied((4, 1))]);
    assert!(place((3, 2)).issues.is_empty());
    assert_eq!(
        place((4, 2)).issues,
        [
            PlacementIssue::OutOfBounds((6, 2)),
            PlacementIssue::OutOfBounds((6, 1))
        ]
    );
    assert_eq!(board, before);
}

#[test]
fn reports_terrain_and_occupancy_together_and_skips_duplicate_queries() {
    let offsets = [(0, 1), (2, 0), (0, 1)];
    let mut queried = Vec::new();
    let result = preview(
        &offsets,
        (1, 2),
        QuarterTurn::One,
        |cell| {
            queried.push(cell);
            true
        },
        |cell| cell == (0, 2),
        |(_, y)| y < 2,
    )
    .unwrap();
    assert_eq!(queried, [(0, 2), (1, 4)]);
    assert_eq!(result.cells, [(0, 2), (1, 4), (0, 2)]);
    assert_eq!(
        result.issues,
        [
            PlacementIssue::Occupied((0, 2)),
            PlacementIssue::Restricted((0, 2)),
            PlacementIssue::Restricted((1, 4)),
            PlacementIssue::Duplicate((0, 2)),
        ]
    );
}

#[test]
fn empty_footprint_has_no_preview() {
    assert_eq!(
        preview(
            &[],
            (0, 0),
            QuarterTurn::Zero,
            |_| true,
            |_| false,
            |_| true
        ),
        Err(PlacementError::Empty)
    );
}

#[test]
fn overflow_rejects_the_whole_footprint_before_queries() {
    for (anchor, offset, turn) in [
        ((i32::MAX, 0), (1, 0), QuarterTurn::Zero),
        ((0, i32::MIN), (0, -1), QuarterTurn::Zero),
        ((0, 0), (0, i32::MIN), QuarterTurn::One),
    ] {
        assert_eq!(
            preview(
                &[(0, 0), offset],
                anchor,
                turn,
                |_| unreachable!(),
                |_| unreachable!(),
                |_| unreachable!()
            ),
            Err(PlacementError::Overflow { index: 1 })
        );
    }
}

#[test]
fn translation_can_bring_a_rotated_minimum_back_into_range() {
    let result = preview(
        &[(0, i32::MIN)],
        (-1, 0),
        QuarterTurn::One,
        |_| true,
        |_| false,
        |_| true,
    )
    .unwrap();
    assert_eq!(result.cells, [(i32::MAX, 0)]);
}
