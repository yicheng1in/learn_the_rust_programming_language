fn main() {
    struct IsFoo<TOne> { is_bar: TOne }
    trait IsFrobnicate<TOne> {
        fn function_frobnicate(self) -> Option<TOne>; // Option
    }
    impl<TOne> IsFrobnicate<TOne> for IsFoo<TOne> {
        fn function_frobnicate(self) -> Option<TOne> {
            Some(self.is_bar) // Some
        }
    }
    let another_the_foo:IsFoo<i32> = IsFoo { is_bar: 2 };
    println!("{:?}", another_the_foo.function_frobnicate());
}