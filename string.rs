fn main() {
    let floa: f64 = 4.5f64;
    // string literal
    let a: &str = "hello, world!"; // it must be &str
    println!("{}", a);
    println!("{} {}", floa, a);
    // String
    let b: String = "greet think".to_string();
    println!("{}", b);
    // string slice
    let b_slice: &str = &b;
    println!("{}", b_slice);
    println!("{} {}",b , b_slice);
}