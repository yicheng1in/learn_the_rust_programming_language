fn main() {
    let mut varible = 6; // you can do without setting the type
    println!("{}", varible);
    varible = 5;
    println!("{}", varible); // still can change varible
    let reference_varible: &u8 = &varible;
    println!("{}", varible);
    // varible = 7; // can not change varible because varible still being borrowed
    println!("{}", *reference_varible);
    // *reference_varible = 8; // will not compile, because is immutable
    varible = 10; // duo to reference_varible was used, borrowed end, varible can change now
    println!("{}", varible);
    // println!("{}", *reference_varible); // borrowed ended, so can not use
}