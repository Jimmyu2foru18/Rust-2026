// compound data types
// arrays, tuples, slices, and strings (slice string)

// arrays
fn main(){
    let numbers: [i32; 5] = [1,2,3,4,5]; // an array of integers
    println!("Number Array: {:?}", numbers);
    // let mix = [1,2,"apple",true]; // this will throw an error because arrays can only contain values of the same type
    // println!("Mixed Array: {:?}", mix);
    let fruits: [&str; 3] = ["apple", "banana", "orange"]; // an array of strings
    println!("Fruit Array: {:?}", fruits);
    println!("First element: {}", fruits[0]);
    println!("Second element: {}", fruits[1]);
    println!("Third element: {}", fruits[2]);
} 