fn main()
{
    // We can create a string with a default value using the String::from() method
    
    let mut s1 = String::from("My name is Reil");
    println!("Original string is : {}", s1);

    s1.push_str(" programming");

    println!("Updated string : {}", s1);
    
    let s = String::from("abcdefghijklmnopqrstuvwxyz");
    // s[0] = a
    // s[1] = b
    // ::::
    // s[4] = e
    // string slicing
    let slice = &s[3..5];

    println!("String : {}", s);
    println!("Slice : {}", slice);
    let sa = String::from("Rust Programming");

    // Loop through each character in a string using chars() method
    for char in sa.chars() {
        println!("{}", char);
    }
    // Appending to a String
    let mut word = String::new();
    println!("Original String is : {}", word);

    word.push_str("Rust coding");

    println!("Updated String is : {}", word);}