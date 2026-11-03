use cargo_testing::add;

#[test]
fn public_api_works_from_an_integration_test() {
    assert_eq!(add(2, 3), 5);
}
