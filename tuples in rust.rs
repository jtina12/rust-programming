fn main() {
//creating a tuple in rust
    let student :(&str,u8,f32) = ("john",11,96.35);
    println!("{:?}", student); 
    let learner =("anna",15,96.8);
    println!("{:?}", learner); 
// Accessing a tuple
    let t =("hello", 200, 5.34);
    println!("{}", t.0);
// a tuple is immutable,which means we can't change it element at once it is created
    //create a mutable tuple
    let mut wuxia = ("blood rivers","blossom","twin foxs");
    println!("Original tuple ={:?}",wuxia);
    wuxia.1="fox sprit";
    println!("tuple is = {:?}",wuxia);
//we can break down tuples into smaller variables in rust known as destructuring a tuple
    //how to destructure tuple
    let mixture = ("Hello,world", 16, 2.71828);
    
    //destructuring a tuple
    let (message, number, float) = mixture;
    
    println!("message = {:?}", message); 

    println!("number = {}", number);
    println!("float = {}", float);
}    