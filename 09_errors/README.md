# Concepts

* panic: unrecoverable error, symptom of a bug
* Result: recoverable error
* set `RUST_BACKTRACE` environment variable to get a backtrace
* add `[profile.release] panic = 'abort'` to `Cargo.toml` to remove unwind
* `Result` enum has `Ok` and `Err` cases with generic associated data.
* `Result` is similar to `Option` with expect, unwrap and case-specific mappings
* `?` operator automatically returns an error, otherwise unwraps
* `Box<dyn Trait>` allows returning a pointer to any object which implements
  `Trait`. This is Rust's v-table equivalent situation.

# When to panic

* As a general rule: return a `Result` to avoid making a choice for the caller
* If the caller is violating the contract of the function panic is appropriate
* If the program will end up in a bad state:
  * an assumption is broken,
  * a contract is violated,
  * a guarantee isn't possible,
* and this is expected to be infrequent, or downstream code can't work when in a
  bad state, or the error isn't easy to communicate
