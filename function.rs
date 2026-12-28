// function
// i32 is 32 bits signed intergers
fn add_two(a: i32, b: i32) -> i32 { // not main
    // implicit return, no semicolon
    a + b
}
fn main() {
    println!("{}", add_two(2, 3));
}