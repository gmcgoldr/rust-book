use std::fs::File;
use std::io::ErrorKind;
use std::io;
use std::io::Read;
use std::fs;
use std::error::Error;

#[allow(unused_variables)]
#[allow(dead_code)]
fn main() {
    // handy trick: get type by assigning to wrong type:
    // let f: () = File::open("hello.txt");
    let f = File::open("doesnotexist.txt");
    // note: `Result` is a generic, with different associated data for the
    // Ok and Err cases. This particular function reutnrs a file or io::Err.

    match f {
        Ok(file) => println!("{:?}", file),
        Err(error) => println!("{:?}", error),
    };

    let f = File::open("doesnotexist.txt");

    // return another result, but apply the closure to the error (here it will
    // turn it into the unit type)
    let result = f.map_err(|err| {
        if err.kind() == ErrorKind::NotFound {
            println!("file not found, maybe make the file here");
        } else {
            println!("not sure, maybe panic");
        }
    });
    // can also use expect to panic with an error message

    // allow the caller to handle errors
    let r = read_file();
    let r = read_file_2();
    let r = read_file_3();
    let r = generic_error();
}

fn read_file() -> Result<String, io::Error> {
    // get a result
    let f = File::open("doesnotexist.txt");

    let mut f = match f {
        // extract the ok value, the file, and bind to f
        Ok(file) => file,
        // return early if error (doesn't bind to f, no problem on type)
        Err(e) => return Err(e),
    };

    let mut s = String::new();

    // try to read into a string and return this outcome
    match f.read_to_string(&mut s) {
        // don't care for ok value, just return string in Ok
        Ok(_) => Ok(s),
        // propagate error
        Err(err) => Err(err),
    }
}

fn read_file_2() -> Result<String, io::Error> {
    let mut s = String::new();
    // ? operator returns an error, or unwraps the ok value. Note that the
    // error must be of the errot type in the function signature, or must 
    // implement the from trait which can conver to that type.
    File::open("doesnotexist.txt")?.read_to_string(&mut s)?;
    Ok(s)
}

fn read_file_3() -> Result<String, io::Error> {
    // actually this is already in the standard library
    fs::read_to_string("doesnotexist.txt")
}

// here we're returning aribtrary error data which implements Error
#[allow(unused_variables)]
fn generic_error() -> Result<(), Box<dyn Error>> {
    let f = File::open("doesnotexist.txt")?;
    Ok(())
}
