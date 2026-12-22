use std::env;

mod app;
mod helpers;
mod operations;
mod types;

use crate::app::stand_alone::run_stand_alone;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        println!("Usage: {} --help", args[0]);
        return;
    }

    match run_stand_alone(args) {
        Ok(()) => {}
        Err(e) => {
            println!("Error: {}", e);
        }
    }
}
