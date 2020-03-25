use std::num::Wrapping;

// attribute to disable compilation warnings lints
#[allow(dead_code)]
#[allow(unused_variables)]
fn main() {
    // shadowing is allowed
    let x = 5;
    let x = x + 2;

    // shadowing can change type
    let spaces = "   ";
    let spaces = spaces.len();

    // constants are allowed, must be annotated, must be constant expression
    const SOME_VALUE : u32 = 100_000;

    // integral types
    let x: i8 = 127;
    let x: u32 = 256;
    let x: usize = 10;

    // literal suffixes
    let x = 64u32;

    // integer overflow is a bug, use wrapping
    let x = Wrapping(0u32);
    let y = Wrapping(1u32);
    let x = x - y;

    // character type
    let heart_eyed_cat = '😻';

    // tuples
    let t: (u32, bool, char) = (32, true, 'c');
    let x = t.0;  // access an item in the tuple
    let (x, y, z) = t; // destructuring

    // arrays (on stack, fixed size, same data type)
    let a: [i32; 5] = [1, 2, 3, 4, 5];
    let x = a[0];
    // can't access items outside bounds, will cause runtime error

    // statements end in ; and do not return a value, cannot be bound, whereas
    // expressions return a value
    let x = 5;
    // value of 5 is ignored due to new scope, let ... ; is a statement
    let y = {
        let x = 1;
        x + 1  // this is an expression which returns when scope exits
    };

    // function has an expression `5` which returns
    let x = five();
    let x = plus_one(x);

    // `if` statement has no braces around expressions, and expressions must be
    // bool. `if` statements are expressions, their arms can return, must be
    // same type
    let x = 3u32;
    let x = if x > 5u32 {
        5
    } else {
        x
    };

    // loops can also return
    let mut count = 0;
    let x = loop {
        count += 1;
        if count == 10 {
            break count * 2;
        }
    };

    // while is also available, and for can run over an iterable
    let a = [10, 20, 30, 40, 50];
    // note need to call iter() to get something which has iteration state
    for element in a.iter() {
        println!("the value is: {}", element);
    }

    // there's also the concept of ranges
    for i in (1..4).rev() {
        println!("countdown: {}", i);
    }
}

// functions can be defined in any order, types cannot be inferred here

fn five() -> i32 {
    5 // this is an expression
}

fn plus_one(x: i32) -> i32 {
    x + 1
}
