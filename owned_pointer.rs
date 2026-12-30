fn main() {
    let mut mined: Box<u8> = Box::new(4);
    println!("{}", mined);
    *mined = 6; // this is dereference
    println!("{}", mined);
    let mut is_mined_now = mined;
    println!("{}", is_mined_now);
    *is_mined_now += 5;
    println!("{}", is_mined_now);
    // println!("{}", mined); // you can not doing this
}