# Dependencies

Include the `rand` crate as a dependency, add to the `Cargo.toml`:

```
[dependencies]
rand = "0.5.5"
```

This is short hand for `^0.5.5` which means cargo will automatically get the
largest version number compatible with `0.5.5`. Updating in the future will not
increase to a version that is incompatible with this one unless reconfigured.

See [crates.io](https://www.crates.io/).

## Program concepts

* traits in scope to use an implementation of said trait
* matching to all enum cases
* panic if a `Result` is `Err`
* control logic for `Result` using match (and unpacking) 
* print formatting
