fn main() {
    // fixed size array
    let four_integer: [i32; 4] = [2, 3, 4, 5];
    println!("{:?}", four_integer);
    // dynamic array, vector
    let mut the_vector: Vec<i32> = vec![2, 3, 4 ,5];
    println!("{:?}", the_vector);
    the_vector.push(6);
    println!("{:?}", the_vector);
    // slice
    let the_vector_slice: &[i32] = &the_vector;
    println!("{:?}", the_vector_slice);
    println!("{:?} {:?}", the_vector, the_vector_slice);
}