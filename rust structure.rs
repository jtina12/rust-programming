//STRUCTURE IN RUST
//    structures are user-defined data types used to store different tyes of data together
//struct StructName {
    //field1: DataType,
    //field2: DataType,
  //  field3: DataType,
//}

//The Definition
struct Person {
    name: String,
    age: u8,
    height: u8,
}
struct Person1 {
    name: String,
    age: u8,
    is_student: bool,
}
fn main() {
 //The Instantiation
    let person = Person {
        name: String::from("John"),
        age: 28,
        height: 182,
    };
    let person1 = Person {
    name: String::from("John"),
    age: 28,
    is_student: true,
    };
    // Accessing the Data
    println!("Name : {}", person1.name);
    println!("age : {}", person1.age);
    println!("Is student : {}", person1.is_student);
    //The Extraction (Destructuring fields in rust)
    let Person { name, age, is_student } = person1;
    
}  