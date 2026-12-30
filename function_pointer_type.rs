fn main() {
    fn function_fibonacci(a: u32) -> u32 {
        match a {
            0 => 0, // in learn x in y minutes shows: 0 => 1,
            1 => 1,
            _other => function_fibonacci(a - 1) + function_fibonacci(a - 2),
        }
    }
    type TheFunctionPointer = fn(u32) -> u32;
    let the_fib : TheFunctionPointer = function_fibonacci;
    println!("{}", the_fib(5)); // 5
}