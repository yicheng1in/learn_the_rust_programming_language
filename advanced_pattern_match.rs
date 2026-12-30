fn main() {
    enum OptionalOfIThirtyTwo {
        OfAnIThirtyTwo(i32),
        IsNothing,
    }
    struct IsFooBar { a: i32, b: OptionalOfIThirtyTwo }
    let the_bar_one: IsFooBar = IsFooBar { a: 0, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(0) };
    match the_bar_one {
        IsFooBar { a: 0, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(0) } => println!("number are zero"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } if c == d => println!("number are same"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } => println!("different number"),
        IsFooBar { a: _e, b: OptionalOfIThirtyTwo::IsNothing } => println!("second is nothing"),
    }
    let the_bar_two: IsFooBar = IsFooBar { a: 2, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(2) };
    match the_bar_two {
        IsFooBar { a: 0, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(0) } => println!("number are zero"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } if c == d => println!("number are same"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } => println!("different number"),
        IsFooBar { a: _e, b: OptionalOfIThirtyTwo::IsNothing } => println!("second is nothing"),
    }
    let the_bar_three: IsFooBar = IsFooBar { a: 3, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(4) };
    match the_bar_three {
        IsFooBar { a: 0, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(0) } => println!("number are zero"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } if c == d => println!("number are same"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } => println!("different number"),
        IsFooBar { a: _e, b: OptionalOfIThirtyTwo::IsNothing } => println!("second is nothing"),
    }
    let the_bar_three: IsFooBar = IsFooBar { a: 5, b: OptionalOfIThirtyTwo::IsNothing };
    match the_bar_three {
        IsFooBar { a: 0, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(0) } => println!("number are zero"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } if c == d => println!("number are same"),
        IsFooBar { a: c, b: OptionalOfIThirtyTwo::OfAnIThirtyTwo(d) } => println!("different number"),
        IsFooBar { a: _e, b: OptionalOfIThirtyTwo::IsNothing } => println!("second is nothing"),
    }
    // there are 8 warnings
}