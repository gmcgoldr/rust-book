# Concepts

* lifetimes tell the compiler about the *relative* lifetime of a a group of
  variables
* in a function signature, the objective is to know how the lifetime of the
  result relates to the lifetime of the inputs
* when multiple variables are assigned the same lifetime, then the compiler
  understands that lifetime to be the *shortest* of the variable lifetimes
* in a struct (also anonymous struct in enum), lifetimes are used to indiate how
  long fields live if they, owned by the struct, and the struct cannot outlive
  any of its fields
* while at least one lifetime is needed in a struct to ensure the struct itself
  doesn't outlive that lifetime, multiple can be used in case methods of the
  struct need derive data from one field or another with different lifetimes.

# Lifetime elision

* if a single reference parameter exists, and the output is a reference, their
  lifetimes are automatically annotated as the same
* if a method is implemented for a reference to self, the output is given the
  same lifetime as self, but this can obviously be wrong in some cases, then
  a proper annotation must be given