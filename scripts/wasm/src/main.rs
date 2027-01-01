//! Prints the digest of the number of moments given as an argument.
fn main() {
    let count = std::env::args().nth(1).and_then(|count| count.parse().ok()).expect("a count");
    println!("{}", leaptick_wasm_check::digest(count));
}
