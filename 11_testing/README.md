# Testing

The object of testing is to gain confidence that your code is correct: it does
what you expect it to do.

* unit tests should be added directly into the source file they are testing
* unit tests *can* see private functions as they are in the same mod level
* integration tests should be added to a `tests` directory which cargo 
  looks into for tests

```
cargo test
cargo test name_filter
cargo test -- --show-output
cargo test -- --ignored
```

# Concepts

* attribute is metadata about a piece of code, used by the compiler
* test results are derived from panics, can use panic! directly, but 
  macros `assert!`, `assert_eq!` and `assert_neq!` are clearer
* macros aslo allow adding a formatted message
* can also use `Result` for tests
