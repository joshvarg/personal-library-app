use std::io::{self, Write};
use rusqlite::{Connection,Result};


mod db;
fn main() {
    let _library: db::Library = db::Library::new_in_memory().unwrap();
    println!("assignment complete")
}
