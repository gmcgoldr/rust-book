use std::env;
use std::process;

use minigrep;
use minigrep::Config;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args).unwrap_or_else(|err| {
        eprintln!("unable to parse arguments: {}", err);
        process::exit(-1);
    });

    if let Err(err) = minigrep::run(&config) {
        eprintln!("error running program: {}", err);
        process::exit(-1);
    }
}
