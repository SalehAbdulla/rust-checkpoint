// Test cases from the official reboot01 / 01-edu `min_and_max_test` suite.
// Same tests the checkpoints run. Execute them locally with: cargo test
use min_and_max::min_and_max;

#[test]
fn test_min_and_max() {
    let (min, max) = min_and_max(0, 0, 0);

    assert_eq!(min, 0);
    assert_eq!(max, 0);

    let (min, max) = min_and_max(1, 2, 3);

    assert_eq!(min, 1);
    assert_eq!(max, 3);

    let (min, max) = min_and_max(-1, -2, -3);

    assert_eq!(min, -3);
    assert_eq!(max, -1);

    let (min, max) = min_and_max(14, -12, 3);

    assert_eq!(min, -12);
    assert_eq!(max, 14);
}
