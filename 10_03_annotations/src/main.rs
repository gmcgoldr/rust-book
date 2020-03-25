// lifetime annotations relate lifetimes of inputs to lifetime of output, here
// at compile time it can't be know if a or b is returned, and if they had
// different lifetimes then the resulting lifetime can't be known. Here we say
// the output will have the same lifetime as the common (smallest) lifetime 
// of the two parameters.
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

#[allow(unused_variables)]
// need only annotate the parameters which related to the return value
fn not_actually_longest<'a>(a: &'a str, b: &str) -> &'a str {
    a
}

// lifetime infered by elision
fn still_not_actually_longest(a: &str) -> &str {
    a
}

#[derive(Debug)]
struct Something<'a, 'b> {
    field1: &'a str,
    field2: &'a str,
    field3: &'b str,
}

// note that a' is necessary here as it is part of Something's type
#[allow(dead_code)]
impl<'a, 'b> Something<'a, 'b> {
    // lifetime infered by elision to be that of self, which is the shortest of
    // a and b
    fn do_something(&self) -> &str {
        self.field1
    }

    // error: elision will try to annotate the output to have the same lifetime
    // as self, but other can have a different lifetime
    // fn do_something_else(&self, other: &str) -> &str {
    //     other
    // }
    // note: introducing lifetime not realted to the fields' lifetimes
    fn do_something_else<'c>(&self, other: &'c str) -> &'c str {
        other
    }

    // here we're saying the output as the lifetime of the minimum of fields1,
    // field2 and other
    fn do_something_odd(&self, other: &'a str) -> &'a str {
        other
    }

    // explicitely saying that this has lifetime b, which could be longer than
    // the struct's lifetime
    fn do_something_long(&self) -> &'b str {
        self.field3
    }
}

#[allow(dead_code)]
#[allow(unused_variables)]
#[allow(unused_assignments)]
fn main() {
    // note to_string, as_str, gets a reference with a lifetime, because
    // string literals have type &static str, so their lifetime is global
    let b = "some longer string".to_string();
    let a = "some string".to_string();
    let c = longest(a.as_str(), b.as_str());
    println!("{}", c);

    let c;
    let a = "some longer string".to_string();
    {
        let b = "some string".to_string();
        c = longest(a.as_str(), b.as_str());
        println!("{}", c);
    }
    // error: c has same liftime as b, since it is annotated with the common
    // lifetime of a and b, so c doesn't live long enough to reach this code
    // println!("{}", c);

    not_actually_longest(a.as_str(), b.as_str());
    // notice this works because of lifetime elision: compiler here sees
    // that there's really only one option for the output lifetime
    still_not_actually_longest(a.as_str());

    let s1 = String::from("str1");
    let s3 = String::from("str3");
    let s4 = String::from("str4");
    let s;
    let something;
    let something_else;
    {
        let s2 = String::from("str2");
        s = Something{ field1: &s1, field2: &s2, field3: &s3 };
        println!("{:?}", s);

        something = s.do_something();
        println!("{}", something);

        something_else = s.do_something_else(&s4);

        let something_odd;
        {
            let s5 = String::from("str5");
            something_odd = s.do_something_odd(&s5);
            println!("{}", something_odd);
        }
        // error: output is annotated with shortest of field1, 2 and s5
        // println!("{}", something_odd);
    }

    // note: program knows s4 has lifetime longer than s, so no problem here
    println!("{}", something_else);
    // error: the lifetime of s is that of s2 as it takes the shortest of all
    // its fields
    // println!("{}", something);
}
