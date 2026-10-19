// Test cases from the official reboot01 / 01-edu `lucas_number_test` suite.
// Same tests the checkpoints run. Execute them locally with: cargo test
use lucas_number::lucas_number;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lucas_number_test() {
        assert_eq!(lucas_number(2), 3);
        assert_eq!(lucas_number(5), 11);
        assert_eq!(lucas_number(10), 123);
        assert_eq!(lucas_number(13), 521);
        assert_eq!(lucas_number(25), 167761);
    }
}
