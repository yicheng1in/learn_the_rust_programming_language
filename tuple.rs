fn main() {
    // tuple
    let a: (i32, &str, f64) = (2, "greet", 4.5);
    println!("{:?}", a);
    // destructure
    let (b, c, d) = a;
    println!("{} {} {}", b, c, d);
    // indexing
    println!("{}", a.1);
}