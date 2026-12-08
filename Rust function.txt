// Rust function
// function are reusable blocks of code that perform a specific task
// we fn keyword to define a function

fn display()
{
    println!("welcome to functions in rust");
}

// function to add two numbers
fn add(){
    let a = 20;
    let b = 29;
    let sum = a + b;
    println!("sum of a and b ={}", sum);
}

// finding maximum number among two given in separate
fn find_max(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

// rust function to return variable
fn add_sub(a:i32,b:i32) ->(i32,i32)
{
    // The 'return' keyword is optional here, as the last expression is returned implicitly.
    return(a + b, a - b)
}

// function to check if number is even or odd

fn is_even(number :i32)-> bool {
    number%2 == 0
}

fn main(){
    // function call
    display();
    add();
    
    // Call the corrected function name
    let max = find_max(18, 78);
    println!("maximum value is : {}", max);
    
    let (sum, diff) = add_sub(4, 1);
    println!("sum ={}, Difference is ={}", sum, diff);
    
    // even or odd
    let num=7;
    // Call the corrected function name
    if is_even(num)
    {
        println!("{} is even",num);
    }
    else {
          println!("{} is odd",num);
    }
    
    // Closures
    let print_text = || println!("Hello,World");
    print_text();
    
    // define closure to add 1 to an integer and store it in a variable 
    let add_one = |x:i32| x+1;
    
    // call closure and store the result in a variable
    let result = add_one(2);
    println!("result = {}",result );
}