// numbers
fn main() {
    // immute bind number
    let a: i32 = 2;
    println!("{}", a);
    // interger, float, suffix
    let b: i32 = 3i32;
    let c: f64 = 4.5f64;
    println!("{}", b);
    println!("{}", c);
    // type inference
    let implicit_d = 6;
    let implicit_e = 7.8;
    println!("{}", implicit_d);
    println!("{}", implicit_e);
    let sum_of_a_b = a + b + 9;
    println!("{}", sum_of_a_b);
    // mutabillity variable
    let mut mutant = 10;
    println!("{}", mutant);
    mutant = 12;
    println!("{}", mutant);
    mutant += 3;
    println!("{}", mutant);
}