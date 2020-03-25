#[allow(unused_variables)]
#[allow(dead_code)]
fn main() {
    // enums are a type that enumerates variants, can be used to view distinct
    // memory types as a single type

    // create a message, of variant Move, which is a struct
    let m = Message::Move { x: 1, y: 2 };
    m.call();

    // `Option` type is infered
    let some_number = Some(5);
    let some_string = Some("a string");
    // None isn't a keyword, its a enum variant included in the default prelude
    // but the enum's generic type isn't known, so must be annotated
    let absent_number: Option<i32> = None;

    // note: Some(...) looks like a constructor, but is not. The braces here
    // is the synthax used to initialize the tuple data associated to the
    // `Some` variant. If it had been a struct, {} would've been used. This is
    // definitely not a function call.

    // how you can't use some_number directly, it could be None. Inversely,
    // if you see i32 somewhere it's definitely not None.
    // won't work: some_number + 5;
    // compiler does a bunch of the leg work for you: forces you to match
    // the cases, or forces you make your assumption explicit

    // options have traits to help deal with the control flow that ensues
    some_number.unwrap(); // not recommended, weakest use of options, you assume
                          // there is a value, panic otherwise, not explicitely branching in case of
                          // None, but at least you have to make the assumption by writine unwrap
    some_number.expect("message"); // similar to unwrap but you provide an error
                                   // message for the panic
    some_number.unwrap_or(0); // provide a default value in case of None
    some_number.unwrap_or_else(|| 0); // compute a default value from a closure

    let a = Message::Quit;
    let b = Message::Message(String::from("something"));
    let c = Message::Move { x: 1, y: 2 };

    // bonus: stack allocated array of enum variants
    for m in [a, b, c].iter() {
        match m {
            Message::Quit => println!("quit"),
            // destructure m
            Message::Message(m) => println!("message {}", m),
            // destructure x, y
            Message::Move { x, y } => println!("move {} {}", x, y),
            _ => (),
        }
    }

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

    let v = Some(5);
    match v {
        // notice the pattern matching and destructuring
        Some(5) => println!("five!"),
        _ => (),
    }

    if let Some(5) = v {
        println!("five!")
    };
}

#[allow(unused_variables)]
#[allow(dead_code)]
enum Message {
    // no associated data, like the union struct
    Quit,
    // associated data is an anonymous struct, note `Move` is not the struct
    // name, it is the variant name
    Move { x: i32, y: i32 },
    // associated data is a single element tuple struct
    Message(String),
    // associated data is an anonymou tuple struct
    ChangeColour(i32, i32, i32),
}

// can implement on enums, they are types
impl Message {
    fn call(&self) {}
}

fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        Some(x) => Some(x + 1),
        None => None,
    }
}

// how Option is defined
//enum Option<T> {
//    Some(T),
//    None,
//}
