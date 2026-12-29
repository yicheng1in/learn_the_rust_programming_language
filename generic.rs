fn main() {
    struct IsFoo<TOne> { is_bar: TOne }
    let the_number: IsFoo<i32> = IsFoo { is_bar: 2 };
    println!("{}", the_number.is_bar);
    enum IsOptional<TTwo> {
        IsValue(TTwo),
        IsNoValue,
    }
    let have_number: IsOptional<i32> = IsOptional::IsValue(3);
    let have_nothing: IsOptional<i32> = IsOptional::IsNoValue;
    match have_number {
        IsOptional::IsValue(numbe) => println!("{}", numbe),
        IsOptional::IsNoValue => println!("nothing here"),
    }
    match have_nothing {
        IsOptional::IsValue(numbe) => println!("{}", numbe),
        IsOptional::IsNoValue => println!("nothing here"),
    }
}