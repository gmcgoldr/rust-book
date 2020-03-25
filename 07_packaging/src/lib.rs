// modules are scopes in which code is organized and made private to the above
// level
mod front_of_house {
    // for things at the same leve as front_of_house to access, must be public
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}

// make hosting look like it is at the same level, and alias
use front_of_house::hosting as host;
// can re-export a path to the upper level
pub use front_of_house::hosting as pub_host;

// import multiple things at once (imports io and io::Write)
use std::io::{self, Write};

// public function is visible outside library
pub fn eat_at_restaurant() {
    // absolute path
    crate::front_of_house::hosting::add_to_waitlist();
    // using module brough into scope
    host::add_to_waitlist();
    // relative path
    front_of_house::hosting::add_to_waitlist();
}

fn server_order() {}

mod back_of_house {
    // public struct, but by default fields are private
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    // public enum has public variants
    pub enum Appetizer {
        Soup,
        Salad,
    }

    fn fix_incorrect_order() {
        cook_order();
        // relative path one level up
        super::server_order();
    }

    fn cook_order() {}
}
