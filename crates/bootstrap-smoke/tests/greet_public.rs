#[test]
fn greets_through_public_api() {
    assert_eq!(bootstrap_smoke::greet("ccutillib"), "hello, ccutillib");
}
