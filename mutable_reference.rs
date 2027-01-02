fn main() {
    let mut variable = 9;
    println!("{}", variable);
    variable = 5; // still can change variable
    println!("{}", variable);
    let reference_variable: &mut u8 = &mut variable;
    // println!("{}", variable); // can not print because variable borrowed as mutable
    // variable = 4; // immutable, because borrowed as mutable
    println!("{}", *reference_variable);
    *reference_variable += 5; // will compile, because is mutable
    println!("{}", *reference_variable);
    variable = 3; // duo to reference_variable was used, borrowed end, variable can change now
    println!("{}", variable);
    // println!("{}", *reference_variable);  // borrowed ended, so can not use
}