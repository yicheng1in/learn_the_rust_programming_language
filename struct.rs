fn main() {
    // struct
    #[derive(Debug)]
    struct PointOne {
        a: i32,
        b: i32,
    }
    let origin_one: PointOne = PointOne { a: 0, b: 0 };
    println!("{:?} {} {}", origin_one, origin_one.a, origin_one.b);
    // tuple struct
    #[derive(Debug)]
    struct PointTwo(i32, i32);
    let origin_two = PointTwo(0, 0);
    println!("{:?} {} {}", origin_two, origin_two.0, origin_two.1);
    // enum
    #[derive(Debug)]
    enum DirectionFour {
        Up,
        Down,
        Left,
        Right,
    }
    let the_up = DirectionFour::Up;
    let the_down = DirectionFour::Down;
    let the_left = DirectionFour::Left;
    let the_right = DirectionFour::Right;
    println!("{:?} {:?} {:?} {:?}", the_up, the_down, the_left, the_right);
    // enum with field
    #[derive(Debug)]
    enum OptionalOfIThirtyTwo {
        OfAnIThirtyTwo(i32),
        IsNothing,
    }
    let three: OptionalOfIThirtyTwo = OptionalOfIThirtyTwo::OfAnIThirtyTwo(3);
    let the_nothing = OptionalOfIThirtyTwo::IsNothing;
    println!("{:?} {:?}", three, the_nothing);
    match three {
        OptionalOfIThirtyTwo::OfAnIThirtyTwo(numbe) => println!("{}", numbe),
        OptionalOfIThirtyTwo::IsNothing => println!("nothing here"),
    }
}