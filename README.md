# Rust Book

Notes and exercises from the rust book: <https://doc.rust-lang.org/book/>.
This was attempted in early 2020 and might not reflect the current contents of the Rust Book.

These notes are from the perspective of coming from C++ to Rust.
Some comments will be obvious or superfluous to users coming from more functional languages than C++.

## Installing Rust

```bash
curl https://sh.rustup.rs -sSf | sh
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
source ~/.bashrc
rustup update
BROWSER=firefox rustup doc
```

## Documentation

* Document the following line of code (module, function, item ...) with `/// markdown here`
* Document the containing code (e.g. top of module) with `//! markdown here`
* Test will automatically run markdown marked code in documentation

## Reading rust code

Rust ends up looking like a mix of C++ and Scala due to its templating and functional features (closures, iterators etc.).
But there are a few sticking points:

* the concept of constructors / calling an object doesn't really exist:
  * structs are constructed with a `Name { field: value }` syntax
  * tuples are constructed with a `Name(value)` syntax which looks like a function call, but is not, its like writing `(value)` in the case of an anonymous tuple.
  * a function which maps some parameters to a constructed struct is just an associated function, typically called `new`

* destructuring is seen everywhere, and can look a bit like python-esq dict and tuple destructuring but is much more involved:
  * destructuring happens as part of pattern matching
  * patterns come with an associated value in a statement (e.g. `match value { pattern => expression }`)
  * some pattern uses are refutable, that is a value can be associated with a pattern that doesn't match it (e.g. `if let Some(x) = None {};`)
  * other pattern uses are irrefutable, the if the value doesn't match the pattern, this is a compile error
  * places where patterns occur, and whether or not they are refutable
    * `match value { pattern => expression }`, refutable
    * `if let pattern = expression {}`, refutable
    * `while let pattern = expression {}`, refutable
    * `for pattern in values {}`, irrefutable
    * `let pattern = value;` irrefutable
    * `fn name(pattern); name(value);` irrefutable
  * statements that use refutable patterns have some code branch to handle the situation that the value doesn't match the pattern
  * in all cases, the pattern can destructure tuples, structs, enums and references from the value, by using the same operators as would've been used to go from the destructured value to the structured one.

## Disentangling ownership and pointers

At first glance borrows look like c++ pointers, but this is misleading.
In particular, there is no equivalent in the c++ language to rust's ownership, and borrows are primarily tools for tracking owernship.

Problems solved by C++ pointers:

* a value of a given type can be none or be an object of the type
* passing heap allocated data without re-allocating
* multiple variables pointing to the same data
* uniform view of heterogenous values with some common functionality (when used with classes, polymorphism)

And in particular, C++ references are a sub-set, where they don't admit null values, as often you want the other benefits of a pointer but don't want to expose yourself to the landmine field of null pointer errors.

***Don't think of rust borrows as const and non-const pointers.***

* the problem of nullable values in rust is solved with `Option`, has the benefit of not muddling this with ownership.
* as a consequence of the `Option` design, null values are never surprising and "taking" a value explicitely must leave the original owner null.
* an immutable borrow is like a reference in that it allows to share data, but it also carries the promise that ***no other code can modify*** the value while the borrow is in scope
* a mutable borrow is better though of as an ***exclusive borrow***, ensuring that no other code can access its value such that modifications are safe.

***Rust pass-by-value is the transfer of ownership, i.e. consuming***

## Lifetimes

Lifetimes are part of the type system.
Types in C specify something about how data is laid out in memory.
In rust the type system also tracks how long data is valid in memory.
This is purely relative: does a outlive b.

***Rust types express how data is laid out in memory, and how long it will remain in memory relative to other data (lifetime annotations).***

A variable is invalid when it goes out of scope, and when it gets moved into a new scope.

The easiest way to think of this is a function which takes two references and returns one or the other based on some conditions not known at compile time.
At compile time it is still possible to know that the result is valid *no longer* than the shortest of the two lifetimes.

And you won't be allowed to use the result any longer than that shorter of the two lifetimes.
If you really need to use a result for some lifetime which can be known only at runtime, then you need reference counting (and this is the same in C++, or you could just blindly hope everything works out).

If you really have a case where you definitely know the lifetime of an object but the compiler cannot (e.g. interfacing with an ABI and trusting the spec), then lieftimes can be ignored in an `unsafe` code block.

It's hard to fully motivate this concept in words, examples are best.
But in effect this alleveiates a large class of "cache invalidation" head scratching.
You still have to scratch your head to come up with variable names though.

# Virality of mutability

```rust
struct InnerData {
    field: u32,
}

struct OuterDataOwned {
    field: InnerData,
}

struct OuterDataRef<'a> {
    field: &'a mut InnerData,
}

fn main() {
    // clearly nothing is mutable
    let inner_data = InnerData { field: 1 };
    let data = OuterDataOwned { field: inner_data };
    data.field.field = 10;  // error: cannot assign
    data.field = InnerData { field: 10 };  // error: cannot assign
    
    // `inner_data` is mutable, but it is then moved into an immutable variable
    // so the original variable which was mutable is no longer valid, and there
    // was no need for it to be mutable since the only action taken with it was
    // to move it
    let mut inner_data = InnerData { field: 1 };
    let data = OuterDataOwned { field: inner_data };
    data.field.field = 10;  // error: cannot assign
    data.field = InnerData { field: 10 };  // error: cannot assign
    
    // following the same logic, this is valid. `inner_data` was never mutated,
    // it was just moved, and the *new* variable `field`, is mutable because
    // it is owned by a mutable struct
    let inner_data = InnerData { field: 1 };
    let mut data = OuterDataOwned { field: inner_data };
    data.field.field = 10;
    
    // this is also perfectly valid, `inner_data` was moved into a mutable 
    // variable, and that variable was re-assigned new data, which simply
    // invalidates `inner_data`
    let inner_data = InnerData { field: 1 };
    let mut data = OuterDataOwned { field: inner_data };
    data.field.field = 10;
    data.field = InnerData { field: 20 };
    
    // this says `inner_data` should be moved into `field`, but the type of
    // `field` is a mutable borrow, so an object cannot be moved there directly
    let inner_data = InnerData { field: 1 };
    let data = OuterDataRef { field: inner_data };  // error: mismatched type
    
    // this says, take a mutable reference to an immutable variable. The
    // assignment into `field` would be fine, but the mutability of `inner_data`
    // is important here since that variable lives on
    let inner_data = InnerData { field: 1 };
    let data = OuterDataRef { field: &mut inner_data };  // error: cannot borrow
    
    // woahh, `data` is immutable, but clearly some field within `data` was
    // mutated. `field` is immutable, meaning the reference it holds cannot 
    // change. And it didn't it's still referring to the same object. The
    // contents of that reference is not impacted by the mutability of `data`,
    // since `data` doesn't own that content. 
    let mut inner_data = InnerData { field: 1 };
    let data = OuterDataRef { field: &mut inner_data };
    data.field.field = 10;
    
    // just to show that the `field` in `data` is in fact immutable
    let mut inner_data = InnerData { field: 1 };
    let mut inner_data_10 = InnerData { field: 10 };
    let data = OuterDataRef { field: &mut inner_data };
    data.field = &mut inner_data_10;  // error: cannot assign
}
```
