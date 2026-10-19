// Test cases from the official reboot01 / 01-edu `lunch_queue` suite, adapted to the
// signature this site uses: `Queue::search(&self, name: &str) -> Option<(&String, &i32)>`
// (the original suite returns owned `(String, i32)`).
// Execute them locally with: cargo test
use lunch_queue::*;

#[test]
fn test_new() {
    let list = Queue::new();
    assert!(list.node.is_none());
}

#[test]
fn test_one_person() {
    let mut list = Queue::new();
    list.add(String::from("Marie"), 14);
    list.rm();
    assert!(list.node.is_none());
}

#[test]
fn test_two_person() {
    let mut list = Queue::new();
    list.add(String::from("Marie"), 13);
    list.add(String::from("Monica"), 54);
    list.rm();

    assert_eq!(list.node.as_ref().unwrap().name, "Monica");
    assert_eq!(list.node.as_ref().unwrap().discount, 54);
}

#[test]
fn test_more_person() {
    let mut list = Queue::new();
    list.add(String::from("Marie"), 20);
    list.add(String::from("Monica"), 15);
    list.add(String::from("Ana"), 5);
    list.add(String::from("Alice"), 35);
    list.rm();

    assert_eq!(list.node.as_ref().unwrap().name, "Alice");
    assert_eq!(list.node.as_ref().unwrap().discount, 35);

    list.rm();
    list.rm();
    assert_eq!(list.node.as_ref().unwrap().name, "Alice");
    assert_eq!(list.node.as_ref().unwrap().discount, 35);
}

#[test]
fn test_search() {
    let mut list = Queue::new();
    list.add(String::from("Marie"), 20);
    list.add(String::from("Monica"), 15);
    list.add(String::from("Ana"), 5);
    list.add(String::from("Alice"), 35);

    assert_eq!(
        list.search("Ana").map(|(name, discount)| (name.clone(), *discount)),
        Some((String::from("Ana"), 5))
    );

    assert_eq!(
        list.search("Monica")
            .map(|(name, discount)| (name.clone(), *discount)),
        Some((String::from("Monica"), 15))
    );

    assert_eq!(
        list.search("Alice")
            .map(|(name, discount)| (name.clone(), *discount)),
        Some((String::from("Alice"), 35))
    );

    assert_eq!(list.search("someone_that_does_not_exist"), None);
}

#[test]
fn test_invert() {
    let mut list = Queue::new();
    list.add(String::from("Marie"), 20);
    list.add(String::from("Monica"), 15);
    list.add(String::from("Ana"), 5);
    list.add(String::from("Alice"), 35);

    list.invert_queue();
    assert_eq!(list.node.as_ref().unwrap().name, "Marie");
    assert_eq!(list.node.as_ref().unwrap().discount, 20);

    list.rm();
    list.invert_queue();
    assert_eq!(list.node.as_ref().unwrap().name, "Ana");
    assert_eq!(list.node.as_ref().unwrap().discount, 5);
}
