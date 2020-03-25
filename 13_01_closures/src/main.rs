use std::thread;
use std::time::Duration;

// closures can be passed around and have type Fn, FnMut, or FnOnce depending
// if they captured environment with borrow, mutable borrow or move
struct Cacher<T, U: Fn() -> T> {
    result: Option<T>,
    calculation: U,
}

// note: this implementation is only for those cachers whose value is Copy,
// otherwise value() as defined here is not implemented
impl<T, U> Cacher<T, U> where T: Copy, U: Fn() -> T {
    fn new(calculation: U) -> Cacher<T, U> {
        Cacher { calculation, result: None }
    }

    fn value(&mut self) -> T {
        match self.result {
            Some(value) => value,
            None => {
                let value = (self.calculation)();
                self.result = Some(value);
                value
            }
        }
    }
}

fn main() {
    // parameters are given in ||, body follows in {}, if the body is one-liner
    // the {} can be comitted
    let expensive_function = || {
        println!("calculating...");
        thread::sleep(Duration::from_secs(1));
        1
    };

    let mut cacher = Cacher::new(expensive_function);

    let value = cacher.value();
    println!("{}", value);
    let value = cacher.value();
    println!("{}", value);

    // example of FnMut closure
    let mut v = vec![1, 2, 3];
    let mut modifies_vec = |value: u32| { v[0] = value };
    modifies_vec(5);
    println!("{:?}", v);

    // example of FnOnce closure
    let v = vec![1, 2, 3];
    let moves_vec = move |idx: usize| -> u32 { v[..idx].iter().sum() };
    let sum = moves_vec(2);
    println!("{}", sum);
    // error: v has been moved into the closure
    // println!("{:?}", v);

    // type inference can make closures very concise, this just returns 1.0
    let dummy = || 1.0;
    println!("{}", dummy());
}
