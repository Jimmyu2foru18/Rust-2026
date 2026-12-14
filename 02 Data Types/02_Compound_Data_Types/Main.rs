// Compound Data Types

// Compound data types can group multiple values into one type. 
// Rust has two primitive compound types: tuples and arrays.
// arrays, tuples, slices, structs, enums, unions, and strings (sliced strings).

//array type
// An array is a fixed-size collection of values of the same type. Arrays are created using
// square brackets and can contain any number of values.
fn main() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // array of 5 integers
    println!("First number: {}", numbers[0]);
    println!("Second number: {}", numbers[1]);
    println!("Third number: {}", numbers[2]);
    println!("Fourth number: {}", numbers[3]);
    println!("Fifth number: {}", numbers[4]);

    //tuple type
    // A tuple is a fixed-size collection of values of different types. Tuples are created using
    // parentheses and can contain any number of values.
    let person: (&str, i32, bool) = ("Alice", 30, true); // tuple with a string, an integer, and a boolean
    println!("Name: {}, Age: {}, Is Employed: {}", person.0, person.1, person.2);
}

//slice type
// A slice is a dynamically-sized view into a contiguous sequence of elements in an array or vector. 
// Slices are created using the `&` operator and can be used to borrow a portion of an array or vector 
// without taking ownership of it.
fn main() {
    let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // array of 5 integers
    let slice: &[i32] = &numbers[1..4]; // slice of the array from index 1 to 3
    println!("Slice: {:?}", slice);
}

//struct type
// A struct is a custom data type that allows you to group related values together.
fn main() {
    struct Person {
        name: String,
        age: u32,
        is_employed: bool,
    }

    let person = Person {
        name: String::from("Alice"),
        age: 30,
        is_employed: true,
    };

    println!("Name: {}, Age: {}, Is Employed: {}", person.name, person.age, person.is_employed);
}

//enum type
// An enum is a custom data type that allows you to define a type by enumerating its possible variants. 
// Each variant can have different types and amounts of associated data.
fn main() {
    enum Direction {
        Up,
        Down,
        Left,
        Right,
    }

    let direction = Direction::Up;

    match direction {
        Direction::Up => println!("Going up!"),
        Direction::Down => println!("Going down!"),
        Direction::Left => println!("Going left!"),
        Direction::Right => println!("Going right!"),
    }
}

//union type
// A union is a custom data type that allows you to define a type that can hold different types of 
// data, but only one at a time. Unions are similar to enums, but they do not have named 
// variants and can hold different types of data in the same memory location.
fn main() {
    union MyUnion {
        i: i32,
        f: f32,
    }

    let my_union = MyUnion { i: 42 };

    unsafe {
        println!("My union holds an integer: {}", my_union.i);
    }
}

//string type
// A string is a dynamically-sized collection of characters. Rust has two main string types:
// 1. `str` - a string slice, which is a reference to a string
// 2. `String` - a growable, heap-allocated string 
fn main() {
    let my_string: String = String::from("Hello, world!"); // create a new String
    let my_str: &str = &my_string; // create a string slice from the String

    println!("String: {}", my_string);
    println!("String slice: {}", my_str);
}

//slice string type
// A string slice is a reference to a portion of a string. String slices are created using 
// the `&` operator and can be used to borrow a portion of a string without taking ownership of it.
fn main() {
    let my_string: String = String::from("Hello, world!"); // create a new String
    let my_str: &str = &my_string[0..5]; // create a string slice from the String

    println!("String: {}", my_string);
    println!("String slice: {}", my_str);
}

// Rust has several compound data types, including arrays, tuples, slices, 
// structs, enums, and unions. Each type has its own characteristics and use cases, 
// and understanding these types is essential for writing efficient and effective Rust code.
