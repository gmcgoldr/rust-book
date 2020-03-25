#[allow(dead_code)]
#[allow(unused_variables)]
fn main() {
    // like an array, it is immutable and coded into the executable, scope is normal
    let s = "hello";

    let mut s = String::from("hello");
    s.push_str(", world");
    println!("{}", s);

    // move s into s2, s becomes invalid. Note that only one variable owns data
    // at a time
    let s2 = s;

    // clone here does a deep copy so that s2 can remain valid
    let s3 = s2.clone();

    // stack data has Copy trait, and therefore clone by default (any type that
    // doesn't implement Drop can be Copy)
    let x = 5;
    let y = x;
    let x = x * 2; // can still use x

    // an immutable object can become mutable once moved, since the immutable
    // one is invalidated, and therefore no guarantees on its data exist
    let v1 = vec![1, 2, 3];
    let mut v2 = v1;
    v2[0] = 5;
    println!("{:?}", v2);
    // error: the immutable object is no longer valid, so from the point of
    // view of any code using that object, its values never changed, they were
    // simply invalidated
    // println!("{:?}", v1);

    // passing to a function behaves like assignment, s2 has been moved into
    // do_something's parameter
    do_something(s2);

    // s3 is invalid, but s has been moved back here
    let s = do_something_else(s3);

    let mut s = String::from("hello");
    // build a reference to s, and pass that, s is still valid as the reference
    // doesn't own the data and can't modify it (even if s is mutable)
    let len = calculate_length(&s);

    // like in prior case, but use a mutable borrow. While s isn't invalid, it
    // can only have one mutable borrow referring to its data in a scope. The
    // reference is actually in the scope of modify_data, so s is still ok.
    modify_data(&mut s);

    // if a mutable borrow exists for some data in a scope, no other borrows
    // are allowed in that scope.

    // it's also not possible to have a dangling reference, i.e. move a
    // reference out of a scope, and that scope drops the data
}

fn do_something(s: String) {
    println!("doing something: {}", s);
    // note s goes out of scope here, is owned by this function, will be dropped
}

fn do_something_else(s: String) -> String {
    s  // expression returns s, it is moved back to the caller
}

fn calculate_length(s: &String) -> usize {
    // s is a reference to a variable, it borrows the data without owning it
    // so the data isn't tied to s' lifetime. But s' data is immutable.
    s.len()
}

fn modify_data(s: &mut String) {
    s.push_str(", world!");
}
