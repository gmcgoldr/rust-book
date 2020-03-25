# Concepts

* enums are a composite type
* enum variants can have associated data
* the associated data can be an anonymous struct
* methods can be implented on them, and match code for each enumerated type
* `Option` is an enum that is included in the prelude, has types `Some<T>` and
  `None`
* Generics allow for a generic type which the compiler makes concrete during
  compilation somewhat like c++ templates
* `Option` has traits to panic if the option is `None` or to use a default value
* abstract structs are allowed inside another struct definition
* destructuring to a named variable
* destructuring `_` placeholder to capture remaining matches
* destructuring with the `()` unit action, resulting in nothing
* `if let` allows to use the `match` desctructuring for a single branch without
  nesting.
