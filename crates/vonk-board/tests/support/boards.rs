pub fn blocked() -> [[u8; 5]; 7] {
    let mut rows = [[0; 5]; 7];
    rows[1][3] = 8;
    rows
}

pub fn footprint(x: i32, y: i32) -> [(i32, i32); 4] {
    [(x, y), (x, y + 1), (x + 1, y + 1), (x + 2, y + 1)]
}

pub const ROWS: [[u8; 5]; 7] = [
    [1, 0, 0, 0, 0],
    [2; 5],
    [3; 5],
    [4; 5],
    [0, 0, 5, 0, 0],
    [6; 5],
    [0, 0, 0, 0, 7],
];
