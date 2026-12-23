#[test]
fn greets_each_name() {
    for (name, expected) in [
        ("world", "hello, world"),
        ("", "hello, "),
        ("Bob", "hello, Bob"),
    ] {
        assert_eq!(crate::greet::greet(name), expected, "name = {name:?}");
    }
}
