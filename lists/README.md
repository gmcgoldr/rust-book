# Learning rust with entirely too many linked lists

This is not from the official book but is a good resource for gaining a deeper
understanding of ownership, and some very practical tools not covered in the
introductory part of the book.

https://rust-unofficial.github.io/too-many-lists

# Concepts

* `y = mem::replace(option, None)` -> `option.take()`
* `match option { None => None, Some(x) => Some(y) }` -> `option.map(|x| y)`
* `match option { Some(ref x) => ...` -> `option.as_ref()`
* getting a reference in a pattern is done with the `ref` keyword, since the
  `&` operator in this case is indicating the derefernce operation.
* likewise, for a mutable reference use the `mut` keyword
* moving part of a struct essentially moves the entire struct, such that it
  cannot end up in an invalid state. More precisely, the struct can no longer
  be moved or borrowed out from its current scope.
* can specify a generic type after the typename using turbofish notation
  `let a: Type<i32> = Type::new()` -> `let a = Type::<i32>::new()`
* only types that are Copy can be returned not by reference form a collection
  that needs to maintain ownership
* mutable references are exclusive, so if something owns a mutable reference,
  that thing needs to be moved, or go out of scope, or have a memory swap, 
  in order for that reference to be used someplace else (e.g. returned)

Covered in document but not in code:

* an object of type enum will use as much space as the largest possible enum
  value
* however, if one enum variant is just a variant, and the other is a non-null
  value, then the enum will either be 0 or the non-null value, like a pointer