fn main() {
    // --- 1. Basic 'if' statement ---
    let num = 10;
    println!("\n--- 1. Basic if ---");
    if num > 0 {
        println!("{} is positive!", num);
    }
    // This line always runs after the 'if' block
    println!("End of program snippet 1.");


    // --- 2. 'if-else' statement ---
    let x1 = -2;
    println!("\n--- 2. if-else ---");
    if x1 > 0 {
        println!("{} is positive.", x1);
    } else {
        // Corrected: The number must be non-positive (<= 0)
        println!("{} is zero or negative.", x1);
    }


    // --- 3. Even or Odd using modulo (%) ---
    let x = 8;
    println!("\n--- 3. Even or Odd ---");
    if x % 2 == 0 {
        println!("{} is an Even number.", x);
    } else {
        println!("{} is an Odd number.", x);
    }


    // --- 4. 'if-else if-else' for multiple conditions ---
    let i = -2;
    println!("\n--- 4. if-else if-else (Positive/Negative/Zero) ---");
    if i > 0 {
        println!("{} is positive", i);
    } else if i < 0 {
        println!("{} is negative", i);
    } else {
        println!("{} is zero", i);
    }


    // --- 5. Finding maximum among three given numbers ---
    let num2a = 120;
    let num2b = 134;
    let num2c = 159;
    let max: i32; // Explicit type is good practice here
    println!("\n--- 5. Finding Maximum of Three ---");

    if num2a > num2b && num2a > num2c {
        max = num2a;
    } else if num2b > num2c {
        // If num2a wasn't the max, we only need to compare num2b and num2c
        max = num2b;
    } else {
        max = num2c;
    }
    println!("Maximum value among {}, {}, and {} is: {}", num2a, num2b, num2c, max);


    // --- 6. 'while' loop (Counting) ---
    let n = 5;
    let mut c = 1; // 'mut' is required to change the value inside the loop
    println!("\n--- 6. Counting 1 to {} with while ---", n);
    while c <= n {
        println!("{}", c);
        c += 1; // increment of the counter
    }


    // --- 7. 'while' loop (Factorial calculation) ---
    let numa = 5;
    let mut numb = 1; // Counter, must be mutable
    let mut numc = 1; // Result, must be mutable
    println!("\n--- 7. Factorial of {} with while ---", numa);

    while numb <= numa {
        numc = numc * numb;
        numb += 1;
    }
    println!("Factorial result is: {}", numc);

    // --- 8. 'for' loop (Summation) ---
    println!("\n--- 8. Finding Sum using 'for' loop (1..n+1) ---");

    let n = 5;
    let mut m = 0;
    // The range (1..n+1) goes from 1 up to (but not including) n+1, which means 1 through n.
    for i in 1..n+1
    {
        m = m + i;     }
    println!("Sum is : {}", m);
    
}


































