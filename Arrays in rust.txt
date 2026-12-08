fn main() {
    //mutable array
    let mut numbers: [i32; 5] = [1, 2, 3, 4, 5];
    numbers[2] = 0;
    println!("{:?}", numbers); 
    //length of array(len())
    println!("arrray length:{}",numbers.len());
    //looping through an array/
    let a = [1,2,3,4,5,6];
    for index in 0..6
    {
        println!("index : {} contain value : {}",index,a[index]);
    }
    let days = ["Monday","Tuesday","Wednesday","thursday"];
    let n = days.len();
    for index in 0..n
    {
        println!("index: {} contain value: {}",index,days[index]);
    }
     // Array declaration (type is [i32; 5])
    let b = [10, 20, 30, 40, 50];
    
    // Mutable variable to store the sum
    let mut sum = 0;
    
    // Loop over the indices from 0 up to (but not including) the length of the array
    for i in 0..b.len() {
        // Add the element at index i to sum
        sum += b[i];
    }
    
    // Print the result
    println!("sum of element is: {}", sum);
   // finding maximum element in a array
    let a1 = [10, 46, 33, 58, 70];
    let mut max;
    let mut min;
    let la1 = a1.len();
    max = a1[0];
    min = a1[0];
    for i in 1..la1 {
    if a1[i] > max 
      {
        max = a1[i];
      }
    if a1[i] < min 
      {
        min = a1[i]; 
      }
      }
    println!("Maximum value is : {}", max);
    println!("Manimum value is : {}", min);
    //slice: access portion of data
    let numa = [1, 2, 3, 4, 5];
    let slice = &numa[1..3];
    println!("{:?}", numa);
    println!("{:?}", slice);
    //omitting start index
    let numq = [1, 2, 3, 4, 5];
    let slice1 = &numq[..3];
    println!("{:?}", numq);
    println!("{:?}", slice1);
    //omitting end index  
    let numw = [1, 2, 3, 4, 5];
    let slice2 = &numw[2..];
    println!("{:?}", numw);
    println!("{:?}", slice2);
    //omitting both start and emd index
    let nume = [1, 2, 3, 4, 5];
    let slice3 = &nume[..];
    println!("{:?}", nume);
    println!("{:?}", slice3);
    // mutable slice
    let mut r = [13,24,35,48,57];
    let slice4: &mut [i32] = &mut r[1..4];
    slice4[1] = 100;
    println!("{:?}", slice4);
    
}