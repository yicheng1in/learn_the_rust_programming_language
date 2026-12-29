fn main() {
    struct IsFoo<TOne> { is_bar: TOne }
    // method
    impl<TOne> IsFoo<TOne> {
        // method need self
        fn is_bar(&self) -> &TOne { // self, borrow
            &self.is_bar
        }
        fn is_bar_mutate(&mut self) -> &mut TOne { // self, mutate, borrow
            &mut self.is_bar
        }
        fn is_into_bar(self) -> TOne { // self, consume
            self.is_bar
        }
    }
    let the_foo: IsFoo<i32> = IsFoo { is_bar: 2 };
    println!("{}", the_foo.is_bar());

    let mut the_multable_foo: IsFoo<i32> = IsFoo { is_bar: 3 };
    println!("{}", the_multable_foo.is_bar());
    *the_multable_foo.is_bar_mutate() = 4;
    println!("{}", the_multable_foo.is_bar());

    let the_into_in_foo: IsFoo<i32> = IsFoo { is_bar: 5 };
    println!("{}", the_into_in_foo.is_bar());
    let a = the_into_in_foo.is_into_bar();
    println!("{}", a);
}