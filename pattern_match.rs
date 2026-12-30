fn main() {
    #[derive(Debug)]
    enum OptionalOfIThirtyTwo {
        OfAnIThirtyTwo(i32),
        IsNothing,
    }
    let the_foo_one = OptionalOfIThirtyTwo::OfAnIThirtyTwo(2);
    match the_foo_one {
        OptionalOfIThirtyTwo::OfAnIThirtyTwo(a) => println!("{}", a),
        OptionalOfIThirtyTwo::IsNothing => println!("nothing here"),
    }
    let the_foo_two = OptionalOfIThirtyTwo::IsNothing;
    match the_foo_two {
        OptionalOfIThirtyTwo::OfAnIThirtyTwo(a) => println!("{}", a),
        OptionalOfIThirtyTwo::IsNothing => println!("nothing here"),
    }
}