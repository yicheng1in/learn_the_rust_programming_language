fn main() {
    let mut variable = 6; // you can do without setting the type
    println!("{}", variable);
    variable = 5; // still can change variable
    println!("{}", variable);
    let reference_variable: &u8 = &variable;
    println!("{}", variable); // can print
    // variable = 7; // can not change variable because variable still being borrowed
    println!("{}", *reference_variable);
    // *reference_variable = 8; // will not compile, because is immutable
    variable = 10; // duo to reference_variable was used, borrowed end, variable can change now
    println!("{}", variable);
    // println!("{}", *reference_variable); // borrowed ended, so can not use
}