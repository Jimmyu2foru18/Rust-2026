// primitive data types in Rust
// int, float, bool, char, tuple, array

// integer types
// rust has several integer types, including signed and unsigned integers of various sizes. 

// The most common integer types are:
// i8, i16, i32, i64, i128, isize (signed integers)
// u8, u16, u32, u64, u128, usize (unsigned integers)

fn main() {
    let x: i32 = 42; // signed 32-bit integer
    let y: u64 = 100; // unsigned 64-bit integer

    println!("signed Integer: {}", x);
    println!("unsigned Integer: {}", y);

    let e: i32 = 2147483647; // signed 32-bit integer
    let f: i64 = 9223372036854775807; // signed 64-bit integer

    println!("signed 32-bit Integer: {}", e);
    println!("signed 64-bit Integer: {}", f);

    // f32 is a 32-bit floating-point number, while f64 is a 64-bit floating-point number.

    // f32 is a 32-bit floating-point number.
    let pi: f32 = 3.14; // 32-bit floating-point number
    println!("value of pi: {}", pi);
    // f64 is the default floating-point type in Rust, and it is generally recommended to use f64 for 
    // most applications, as it provides better precision and range than f32.
    
    let e: f64 = 2.718281828459045; // 64-bit floating-point number
    println!("value of e: {}", e);
    //boolean type
    let is_snowing: bool = true; // boolean value
    println!("is it snowing? {}", is_snowing);
    //character type - char
    // Rust has a char type that represents a single Unicode scalar value.
    let letter: char = 'a'; // character value
    println!("first letter of the alphabet: {}", letter);

    //tuple type
    // A tuple is a fixed-size collection of values of different types. Tuples are created using
    // parentheses and can contain any number of values.
    let person: (&str, i32, bool) = ("Alice", 30, true); // tuple with a string, an integer, and a boolean
    println!("Name: {}, Age: {}, Is Employed: {}", person.0, person.1, person.2);

    //array type
    // An array is a fixed-size collection of values of the same type. Arrays are created using 
    // square brackets and can contain any number of values.
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // array of 5 integers
    println!("First number: {}", numbers[0]);

    // In summary, Rust has several primitive data types, 
    // including integers, floating-point numbers, booleans, characters, tuples, and arrays. 
    // Each type has its own characteristics and use cases, and understanding these 
    // types is essential for writing efficient and effective Rust code.
}

