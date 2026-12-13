fn main() {
    // Hello World
    println!("Hello, world!");

    // Boolean and character types
    let me1: bool = true;
    let me2: bool = false;
    println!("Hello, me = {}", me1);
    println!("Hello, me = {}", me2);
    let myname: char = 'j';
    println!("Hello, i am = {}", myname);

    // Assignment operator
    let x = 200;
    let y = x;
    println!("value of x is: {}", x);
    println!("value of y is: {}", y);

    // Swapping values
    let mut m = 23;
    let mut n = 45;
    let temp;
    println!("before swapping: m = {}, n = {}", m, n);
    temp = m;
    m = n;
    n = temp;
    println!("after swapping: m = {}, n = {}", m, n);

    // Arithmetic operators
    let a = 50;
    let b = 30;
    let c = a + b;
    println!("{} + {} = {}", a, b, c);
    // You can add more arithmetic examples here
    println!("{} - {} = {}", a, b, a - b);
    println!("{} * {} = {}", a, b, a * b);
    println!("{} / {} = {}", a, b, a / b); // Note: Integer division
    println!("{} % {} = {}", a, b, a % b);

    // Compound arithmetic assignment operation
    let mut d = 90;
    let e = 40;
    println!("Before compound operator: d = {}, e = {}", d, e);
    d += e;
    println!("After compound operator: d = {}, e = {}", d, e);

    // Logical operators
    let a_bool = true;
    let res = !a_bool;
    println!("result of !{} is {}", a_bool, res);
    let b_bool = true;
    let c_bool = false;
    let d_bool = b_bool && c_bool;
    println!("result of {} && {} is {}", b_bool, c_bool, d_bool);
    let e_bool = true;
    let f_bool = true;
    let g_bool = e_bool || f_bool;
    println!("result of {} || {} is {}", e_bool, f_bool, g_bool);

    // Type casting
    // create floating-point variable
    let decimal: f64 = 9.6321;
    // convert floating-point type to integer type
    let _integer = decimal as u16;
    let character: char = 'B';
    // Convert char type to u8 integer type
    let integer = character as u8;
    println!("character = {}", character);
    println!("integer = {}", integer);
}