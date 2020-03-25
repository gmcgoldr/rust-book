#[allow(dead_code)]
#[allow(unused_variables)]
#[allow(unused_mut)]
fn main() {
    let mut s = String::from("Hello, world!");
    let pos = first_word_pos(&s);
    println!("{}", pos);
    let first = first_word(&s);
    println!("{}", first);

    // error: `clear` takes a mutable borrow, `first` is an immutable borrow,
    // if `s` is cleared then `first` isn't pointing to a valid string
    //s.clear();

    // slices work for arrays
    let a = [1, 2, 3, 4, 5];
    let slice: &[i32] = &a[1..3];

    // error: `[i32]` and `str` are dynamically sized types, and must be behind
    // a pointer of some kind (reference, Box ...).
    //let something: [i32] = a[1..3];
    //let something: str = s[1..3];
}

fn first_word_pos(s: &String) -> usize {
    let bytes = s.as_bytes();

    // enumerate is implemented for iterators, returns a tuple with index
    // the iterator is an expression which returns a reference to a byte, and
    // in destructuring we're dereferencing (destructuring syntax is opposite
    // of RHS).
    // note: we're dereferencing to a constant so no problem, we can't actually
    // modify the immutable string reference
    for (i, &c) in bytes.iter().enumerate() {
        if c == b' ' {
            return i;
        }
    }
    // note: this is an error since `c` is &u8 not &mut u8, LHS != RHS 
    //for (i, &mut c) in bytes.iter().enumerate() { }

    return s.len();
}

// note that the &String coerces to &str, and its the idiomatic way of
// annotating parameters
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &c) in bytes.iter().enumerate() {
        if c == b' ' {
            // we're taking a slice using [], with as argument the range, and
            // we're taking a reference to that slice. Note that this will 
            // create an error if i is slicing into a utf8 codepoint
            return &s[..i];
        }
    }

    return &s[..];
}