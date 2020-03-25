// integration tests go in tests/

use testing;  // note integration tests use library like any client code
mod common;

#[test]
fn add_two() {
    let s = common::common_setup(); 
    println!("{}", s);  // not seen unless `cargo test -- --nocapture`
    assert_eq!(testing::add_two(2), 2+2);
}

#[test]
// ignore this test by default, use for heavy tests, can be run with flag
#[ignore]
fn add_tow_heavy() {
    assert_eq!(testing::add_two(2), 2+2);
}