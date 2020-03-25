# Definitions

* Package: `Cargo.toml` file with information on building one or more associated
  crates
* Crate: a tree of modules that comprise a binary or library
* Crate root: the source file from which the compiler builds the root module
  of the crate
* Modules: source code encapsulation to control scope and privacy of paths
* Path: naming of structs, functions, modules in relation to the module tree
* Item: functions, methods, structs, enums, modules, constants

# Tree

The package assumes any (single) file named `main.rs` forms the crate root for
the binary crate of the same name as the package, and `lib.rs` forms the crate
root for the library of the same name as the package.

The crate root module is called `crate`. Here's an example crate tree:

```
crate
 └── front_of_house
     ├── hosting
     │   ├── add_to_waitlist
     │   └── seat_at_table
     └── serving
         ├── take_order
         ├── serve_order
         └── take_payment
```

# Paths

Paths are like a filesystem:
  * relative path to anything in the current module
  * absoulte path starts with `crate`
  * path one level above starts with `super`

Path identifiers are separated by `::`

# Privacy

Modules are private by default, meaning anything above them can't see their
contents. Items at the same level can see one-another.

An item can be made public with the `pub` keyword.

# File paths

Source code can be split into paths following the crate tree. So 
`front_of_house` can be a directory, and `hosing.rs` can be a source file
therein.

Instead of defining a module, it is now declared and its code is found in
the approriate path:

`lib.rs`:

```rust
mod front_of_house;
pub use front_of_house::hosting;
```

`front_of_house.rs`:

```rust
pub mod hosting;
```

`front_of_house/hosting.rs`:

```rust
pub fn add_to_waitlist() {}
```