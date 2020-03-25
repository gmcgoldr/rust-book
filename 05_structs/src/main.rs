#[allow(dead_code)]
#[allow(unused_variables)]
#[allow(unused_mut)]
fn main() {
    // must initialize all fields
    let user1 = User {
        email: String::from("user@domain.toplevel"),
        username: String::from("someuser"),
        sign_in_count: 1,
        active: true,
    };
    println!("{}", user1.email);

    // note: entire struct is immutable, can't user1.email = String::from("bleh")

    // remember that the strings here are moved into the parameters and are
    // invalid in this scope (if they were bound to a name)
    let user1 = build_user(String::from("a"), String::from("b"));
    println!("{}", user1.email);

    let user2 = User {
        email: String::from("c"),
        ..user1  // struct update syntax: use remaining field values from user1
    };
    println!("{}", user2.email);

    // tuple struct: tuple with a named type (also note structs can be defined
    // in a block, can't be used by functions outside this block)
    struct Point(i32, i32, i32);
    struct Colour(i32, i32, i32);

    // note: not the same, e.g. can't move `point` into a parameter with type
    // `Colour`, eventhough the data can be worked on the same
    let mut point = Point(1,2,3);
    let mut colour = Colour(1,2,3);

    fn move_point(point: &mut Point) {
        point.0 += 1
    }
    move_point(&mut point);

    // Unit-like struct: gets a named type with no data (for traits)
    struct UnitLike();

    // Now for a classic example
    let width = 3;
    let height = 5;
    let area = rectangle_area_1(width, height);
    println!("{}", area);

    // the two parameters are related, structure would be nice
    let rect = (width, height);
    let area = rectangle_area_2(rect);
    println!("{}", area);

    // but this is poorly documented
    let rect = Rectangle { width, height };
    let area = rectangle_area_3(&rect);
    println!("{}", area);

    // bonus: compiler can automatically implement the Debug trait for structs
    // which allows debug printing
    println!("{:?}", rect);  // debug info about variable
    println!("{:#?}", rect);  // pretty print

    // better to use a method: the scope is clearer
    let area = rect.area();
    println!("{}", area);

    // equivalent but not needed thanks to automatic referencing
    let area = (&rect).area();

    let rect1 = Rectangle { width: 30, height: 50 };
    let rect2 = Rectangle { width: 10, height: 40 };
    let rect3 = Rectangle { width: 60, height: 45 };

    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect1 hold rect3? {}", rect1.can_hold(&rect3));

    let rect = Rectangle::square(10);
    println!("{:?}", rect);
}

#[allow(dead_code)]
struct User {
    // can't use &str if we want the struct to own its data
    username: String,
    email: String,
    sign_in_count: u32,
    active: bool,
}

fn build_user(email: String, username: String) -> User {
    // using field init shorthadn for email and username: no need to repeat
    // field if variable has the same name
    User {
        email,
        username,
        sign_in_count: 1,
        active: true,
    }
}

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn rectangle_area_1(width: u32, height: u32) -> u32 {
    width * height
}

fn rectangle_area_2(rect: (u32, u32)) -> u32 {
    rect.0 * rect.1
}

fn rectangle_area_3(rect: &Rectangle) -> u32 {
    rect.width * rect.height
}

impl Rectangle {
    // no need to annotate self, it is infered to be Rectangle
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

// implementations can be broken into multiple blocks (different sources)
impl Rectangle {
    // associated functions are functions, don't get an instance (no self)
    fn square(size: u32) -> Rectangle {
        Rectangle { width: size, height: size }
    }
}