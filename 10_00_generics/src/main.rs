#[allow(dead_code)]
// T is a type parameter, this struct is defined for any x, y with same type
struct Point<T> {
    x: T,
    y: T,
}

#[allow(dead_code)]
#[derive(Debug)]
// can have multiple type parameters
struct Point2<T, U> {
    x: T,
    y: U,
}

// implementing for any Point<T>
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// implementing for a particular Point<f64>
impl Point<f64> {
    fn distance(&self) ->  f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

impl<T, U> Point2<T, U> {
    // for any T, U, can also have a function with more types V, W
    fn mixup<V, W>(self, other: Point2<V, W>) -> Point2<T, W> {
        Point2 {
            // note: can't borrow self because don't know if x will be copy
            x: self.x,
            y: other.y,
        }
    }
}

// enums can also have generic associated data (e.g. Option and Result)
enum Something<T, U> {
    Val1(T),
    Val2(T, U),
}

struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

trait Summary {
    // abstract
    fn summarize_author(&self) -> String;
    // default implementation (can use what we already know about Summary
    // objects, that they have summarize_author)
    fn summarize(&self) -> String {
        format!("Read more by {}...", &self.summarize_author())
    }
}

// implementing the Summary trait for NewsArticle
impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        format!("{} ({})",  self.author, self.location)
    }
    // can overwrite default
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.content)
    }
}

impl Summary for Tweet {
    // must at a minimum implement abstract
    fn summarize_author(&self) -> String {
        format!("@{}",  self.username)
    }
}

// use trait bound to specify that the type has a trait
fn notify<T: Summary>(item: T) {
    println!("Breaking news: {}", item.summarize());
}

// sytatic sugar (but avoid using when a type is repeated)
fn notify2(item: impl Summary) {
    println!("Breaking news: {}", item.summarize());
}

use std::fmt::Display;

fn some_function<T: Display + Clone>(v: T) -> i32 {
    0
}

fn some_function2<T, U>(p1: T, p2: U) -> i32
    where T: Display + Clone,
          U: Display + Clone {
    0
}

fn summarizable_stuff() -> impl Summary {
    Tweet {
        username: String::from("a"),
        content: String::from("b"),
        reply: false,
        retweet: false,
    }
}

// note here: want to return one of multiple types. Would use enum but if set
// isn't known at compile time, can use box to dynamic Summary. This is v-table
// type stuff I guess, runtime will carry information about implementations
// of boxed object, and then find summary in there.
fn summarizable_stuff_2(is_tweet: bool) -> Box<dyn Summary> {
    // note: if else returns the same type here: box
    if is_tweet {
        Box::new(Tweet {
            username: String::from("a"),
            content: String::from("b"),
            reply: false,
            retweet: false,
        })
    } else {
        Box::new(NewsArticle {
            headline: String::from("a"),
            location: String::from("b"),
            author: String::from("c"),
            content: String::from("d"),
        })
    }
}

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];

    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }

    largest
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Point<T> {
        Point {
            x,
            y,
        }
    }
}

impl<T: Display + PartialOrd> Point<T> {
    fn compare(&self) {
        if self.x >= self.y {
            println!("Largest member is {}", self.x);
       } else {
            println!("Largest member is {}", self.y);
       }
    }
}

#[allow(unused_variables)]
#[allow(dead_code)]
fn main() {
    // point for i32
    let p = Point { x: 1, y: 2};
    // point for f64
    let p = Point { x: 1.1, y: 2.2};
    // without using type inference
    let p: Point<f64> = Point { x: 1f64, y: 2f64 };

    let p = Point2 { x: 1, y: 2.2 };

    // generic method
    let p = Point { x: 1, y: 2};
    println!("{}", p.x());
    let p = Point { x: "a", y: "b"};
    println!("{}", p.x());
    let p = Point { x: 1.1, y: 2.2};
    println!("{}", p.distance());

    let p1 = Point2 { x: 1.1, y: "a" };
    let p2 = Point2 { x: "b", y: 2};
    let p3 = p1.mixup(p2);
    println!("{:?}", p3);

    // note on coherence: can't implement extenral trait on external type,
    // one or both must be local to this crate. Otherwise two pieces of code
    // can have different implementations of traits.
}
