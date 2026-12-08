//vector : is a dynamic (resizable )data structure that can store a list of elements of the same tye.
fn main() {
//A vector creation with vec! macro
   let mut v: Vec<u8> = vec![1, 2, 3];
   v.push(4); // Adds 4 to the end
   println!("v2= {:?}", v); // Output: v2= [1, 2, 3, 4]

   let colors = vec!["blue", "red", "green"];

    // Method 1: Using a loop (Cleaner and more scalable)
    for (i, color) in colors.iter().enumerate() {
        println!("Color at index {} = {}", i, color);
    }

    // Method 2: Safe access with .get()
    // This prevents the program from crashing if an index is missing
    if let Some(first) = colors.get(0) {
        println!("first color = {}", first);
    }
    let colors = vec!["blue", "red", "green"];

    // method 3: access vector elements using the .get() method
    println!("first color = {}", colors.get(0).unwrap());
    println!("second color = {}", colors.get(1).unwrap());
    println!("third color = {}", colors.get(2).unwrap());
    
    // method 4: access vector elements using indexing
    println!("first color = {}", colors[0]);
    println!("second color = {}", colors[1]);
    println!("third color = {}", colors[2]);
    // Adding new value to a vector
    let mut even: Vec<u8>= vec![2,4,6,8,10];
    println!("Original Vector = {:?}", even);

    even.push(12);
    even.push(14);
    even.push(16);

    println!("Updated Vector = {:?}", even);
    // Looping Through a Vector in Rust
    let colors = vec!["black","white","red","blue","green","yellow"];

    for index in 0..6{
        println!("Index : {} --> value: {}", index, colors[index]);
    }
    
    let mut even1 = vec![2,4,6,8,10];
    println!("Original Vector = {:?}", even1);

    even1.remove(3);
    println!("Updated Vector = {:?}", even1);
    even1.remove(1);

    println!("Updated Vector = {:?}", even1);
    
}