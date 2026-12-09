use sha3::{Digest, Sha3_512};
use std::io::{self, Write};

fn main() {
    print!("Enter text: ");
    io::stdout().flush().expect("Failed to flush prompt");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let input = input.trim_end_matches(&['\r', '\n'][..]);
    let digest = Sha3_512::digest(input.as_bytes());
    println!("SHA3-512: {digest:x}");
}
