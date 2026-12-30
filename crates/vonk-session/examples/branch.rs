use vonk_session::CommandTape;

fn main() {
    let mut original = CommandTape::from_bytes(&[1, 2, 3]);
    assert_eq!(original.step(), Some(1));
    let consumed = original.len() - original.remaining();
    let mut branch = CommandTape::from_bytes(&original.bytes()[..consumed]);
    branch.push(9);
    assert_eq!(branch.bytes(), [1, 9]);
    assert_eq!(original.step(), Some(2));
    println!(
        "Original: {:?}, branch: {:?}",
        original.bytes(),
        branch.bytes()
    );
}
