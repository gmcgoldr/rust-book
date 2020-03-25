// this is a data structure suitable for iteration
struct Counter {
    max_value: u32,
    value: u32,
}

impl Counter {
    fn new(max_value: u32) -> Counter {
        Counter {
            max_value: max_value,
            value: 0,
        }
    }
}

// make it an iterator, it will get all the default iterator implementations
impl Iterator for Counter {
    // associated type for this trait, its like a generic, but doesn't
    // alow the a trait to be implemented multiple times for the same struct.
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.value < self.max_value {
            self.value += 1;
            Some(self.value)
        } else {
            None
        }
    }
}

// error: multiple implementations of Iterator for Counter
// impl Iterator for Counter {
//     type Item = u64;
//     ...
// }

// for reference, this is what a generic trait might look like
pub trait GenericIterator<T> {
    fn generic_next(&mut self) -> Option<T>;
}

// the same trait could then be implemented multiple times on counter
impl GenericIterator<u32> for Counter {
    fn generic_next(&mut self) -> Option<u32> {
        if self.value < self.max_value {
            self.value += 1;
            Some(self.value)
        } else {
            None
        }
    }
}

impl GenericIterator<u64> for Counter {
    fn generic_next(&mut self) -> Option<u64> {
        if self.value < self.max_value {
            self.value += 1;
            Some(u64::from(self.value))
        } else {
            None
        }
    }
}

fn main() {
    let v: Vec<u32> = vec![1, 2, 3];

    let v_iter = v.iter();
    for i in v_iter {
        println!("{}", i);
    }
    println!("{:?}", v);
    // error: v_iter has been moved into into the for loop
    // println!("{:?}", v_iter);

    // note: internally, the iterator has a state for which iteration step is
    // is at, and a next method, so looping over it consumes it
    let mut v_iter = v.iter();
    println!("{:?}", v_iter.next());
    println!("{:?}", v_iter.next());
    println!("{:?}", v_iter.next());
    println!("{:?}", v_iter.next());

    // note: the for loop moves the immutable iterator into a mutable ono

    // the `into_iter` and `iter_mut` methods are also available so that the
    // elements iterated over can be moved into the loop body, or borrowed
    // mutably

    // iterators have a variety of methods, those that consume are called
    // consuming adaptors
    let v_iter = v.iter();
    // note: sum is a generic, and needs a type annotation as it can sum into
    // any type that implements the Sum trait from the type of the collection
    let sum: u32 = v_iter.sum();
    println!("{}", sum);
    // error: v_iter has been consumed
    // println!("{:?}", v_iter);

    // here is an iterator adaptor
    let v_iter = v.iter();
    let v_iter_2 = v_iter.map(|x| x + 1);
    // v_iter, hasn't actually done anything
    println!("{:?}", v_iter_2);
    // collect can take an iterator and build a collection from it, but it
    // needs to know which type of collection is desired. The 
    let v2: Vec<_> = v_iter_2.collect();
    println!("{:?}", v2);
    // error: v_iter has been moved into map
    // println!("{:?}", v_iter);

    // example of a closure being used to good effect: filter wants a function
    // which takes an element and returns a bool, but we need additional data
    // to make that decision which the closure captures from its environment
    let filter_value = 2;
    // note: the use of dereferencing in the pattern, because filter is passed
    // a reference to the value iterated over
    let filtered: Vec<_> = v.into_iter().filter(|&x| x == filter_value).collect();
    println!("{:?}", filtered);

    // a custom counter iterator
    let counter = Counter::new(5);
    let values: Vec<_> = counter.collect();
    println!("{:?}", values);

    // this can also be done with a range
    let values: Vec<u32> = (1..6).collect();
    println!("{:?}", values);

    // iterators can be infinite
    let values: Vec<u32> = (1..).take(5).collect();
    println!("{:?}", values);

    // zip ends when it sees none in either of its iterators
    Counter::new(5).zip(Counter::new(5).skip(1)).for_each(|(a, b)| println!("{}, {}", a, b));

    let mut counter = Counter::new(5);
    // here is what happens with a generic trait, the particular implementation
    // of the trait for counter must be infered from a type annotation
    let value: Option<u32> = counter.generic_next();
    println!("{:?}", value);
    // with an associated type, next is specific to counter
    let value = counter.next();
    println!("{:?}", value);
}
