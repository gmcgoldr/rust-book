pub fn contract_says_less_10(a: u32) -> u32 {
    if a >= 10 {
        panic!("a not smaller than 10");
    }
    a
}

pub fn add_two(a: i32) -> i32 {
    a + 2
}

pub struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

// attribute tells rust to hold out this code unless testing, unit tets go here
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // attribute indicates this is a test function (cargo test will run it and
    // report its result)
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle { width: 10, height: 20 };
        let smaller = Rectangle { width: 9, height: 19 };
        // note: can add a failure message
        assert!(larger.can_hold(&smaller), "message string with {}", "formatting");
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let larger = Rectangle { width: 10, height: 20 };
        let smaller = Rectangle { width: 9, height: 19 };
        assert!(!smaller.can_hold(&larger));
    }

    #[test]
    fn adds_two() {
        // will print information about both arguments if fails
        // note arguments need to derive Debug and PartialEq
        assert_eq!(2+2, add_two(2));
    }

    #[test]
    // can test panics occur
    #[should_panic(expected = "a not smaller than 10")]
    fn greater_than_9() {
        contract_says_less_10(10);
    }

    #[test]
    // can use Result instead of panic
    fn test_with_err() -> Result<(), &'static str> {
        if 2 + 2 == 4 {
            Ok(())
        } else {
            Err("something went wrong")
        }
    }
}