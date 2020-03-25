# Concepts

* vectors are generics
* types can be infered for generics based on future actions (`push`)
* dereferencing
* `IntoIter` trait and consuming vectors
* format! macro is useful for joining strings, otherwise need to track move
* strings don't support indexing, can iterate chars or bytes
* `iter` can be called on slices
* `collect` is a generic which turns an `Iter` into a collection, if the 
  collection can be constructed from the `Iter`, useful with type annotations.
* the `_` can be used for type inference
* HashMaps return `Entry` objects which have two variants: Occupied and Vacant.