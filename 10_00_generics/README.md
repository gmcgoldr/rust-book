# Concepts

* `#[derive()]` macro for automatically deriving traits
* similar to C++ templates, can think of the compiler writing a specific 
  version of the code for each combination of type parameters.
* trait bounds allow to define code valid for only types that implement
  certain traits
* e.g. `impl <T: Trait>` will implement something only when T has Trait.
* multiple ways to define trait bounds:
  * `name: impl Trait` shorthand, not good if re-using type in signature
  * `<T: Trait> (name: T)` in the generics, clearer
  * `fn ... -> ... where T: Trait {}` where clause, verbose
