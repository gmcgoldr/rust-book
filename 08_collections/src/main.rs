use std::collections::HashMap;

#[allow(dead_code)]
#[allow(unused_variables)]
fn main() {
    // initialize a vector. Vec is a generic, so here we specify which `new` we
    // want to invoke with a type annotation
    let v: Vec<i32> = Vec::new();
    // initialize a vector and allow type inference to determine its type
    let mut v = Vec::new();
    v.push(1);
    // note that v.push(1.) wouldn't work

    // initialize a vector with initial values
    let mut v = vec![1, 2, 3, 4, 5];
    let third = &v[2];
    println!("third value: {}", third);
    match v.get(2) {
        Some(third) => println!("third value: {}", third),
        None => println!("no third element"),
    }

    v.push(6);
    // note that third is now invalid as push made a mutable borrow (vector
    // might have been re-allocated somewhere else to grow its capacity)

    // note its perfectly valid to get an element without a reference *if* it
    // implements the copy trait
    let third = v[2];
    // however, if the elements of v were some type that doesn't implement
    // `Copy`, then this would fail as it would try to move the element outside
    // the collection

    let v = vec![100, 32, 42];
    for i in &v {
        println!("{}", i);
    }
    println!("{:?}", v);

    let mut v = vec![100, 32, 42];
    for i in &mut v {
        *i += 10;
    }
    println!("{:?}", v);

    // note: for in uses the `IntoIter` trait. `std::Vec` implements `into_iter`
    // for cases of the vector, a reference to the vector, and a mutable ref.
    // in the case of calleing `into_iter` on the vector value, the function
    // called at each loop iteration will *move* the element out of the vector,
    // thus consuming the vector and rendring it invalid.
    let v = vec![100, 32, 42];
    for i in v {
        // values are moved into i, consuming the vector
        println!("{}", i);
    }
    // no longer valid:
    //println!("{:?}", v);

    // note: a variable of type [T; N] (an array), doesn't have `into_iter`
    // implemented. Only on &[T; N] and &mut [T; N]. Because the array can't
    // shrink to give up its values, they can't be moved.
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    // error:
    //for i in a {}
    for i in &a {}

    // Can create vectors (and arrays) of inhomogenous data by using enum to
    // enumerate possible types. Match will ensure all types are handled when
    // iterations happen.

    // This is limiting: full specification of all types must be known at
    // compile time. Traits are used as interfaces otherwise (more like pointer
    // known to derive from a class so that some interface is known).

    enum Cell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let v = vec![Cell::Int(1), Cell::Float(1.1), Cell::Text(String::from("1.1.1"))];

    let data = "initial data"; // &str (string slice)
    let s = data.to_string();
    let s = "initial data".to_string();  // works directly on string litteral
    let s = String::from(data); // equivalent

    let hello = String::from("Dobrý den");  // strings are UTF8

    let mut s = String::from("foo");
    s.push_str("bar");  // note this works on a &str
    println!("{}", s);

    let s1 = "Hello ".to_string();
    let s2 = "world!".to_string();
    // note that s1 is moved by the add operator, but s2 is borrowed
    // can't add to a &str, since the first argumetn needs to be a String proper
    let s3 = s1 + &s2;
    println!("{}", s3);

    let tic = "tic";
    let tac = "tac";
    let toe = "toe";
    // otherwise can use format macro which coerces to &str
    let t = format!("{}-{}-{}", tic, tac, toe);
    println!("{}", t);

    // can't index into strings since it's not clear what to return: byte,
    // code point, cluster?
    // can take slices but will panic if it slices into a code point

    // iterate over chars and bytes
    for c in tic.chars() {
        println!("{}", c);
    }
    for b in tac.bytes() {
        println!("{}", b);
    }

    let teams = ["Yellow", "Blue"];
    let scores = [10, 20];
    // note here: collect is defined for multiple return types, can collect
    // tuples into hashmap. Types of the map are infered.
    let team_scores: HashMap<_, _> = teams.iter().zip(scores.iter()).collect();
    println!("{:?}", team_scores);

    let teams = [String::from("Yellow"), String::from("Blue")];
    let scores = [10, 20];
    // note here: collect is defined for multiple return types, can collect
    // tuples into hashmap. Types of the map are infered.
    let team_scores: HashMap<_, _> = teams.iter().zip(scores.iter()).collect();
    // note that teams can no longer be used, as team_scores has borrows
    // to its values

    let mut h = HashMap::new();
    let k = String::from("a");
    h.insert(k, 10);
    // note k has been moved
    h.insert(String::from("b"), 20);

    // get returns options
    println!("{}", h.get("a").unwrap());

    // implements intoiter
    for (key, value) in &h {
        println!("{}, {}", key, value);
    }

    // Entries can be manipulated to modify / insert
    let e = h.entry("a".to_string());
    println!("{:?}", e);
    println!("{:?}", h);
    h.entry("a".to_string()).or_insert(20);
    h.entry("c".to_string()).or_insert(20);
    println!("{:?}", h);

    // entry or_insert returns a mutable reference
    let s = "hello world wonderful world";
    let mut h = HashMap::new();
    for word in s.split_whitespace() {
        let count = h.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{:?}", h);
}
