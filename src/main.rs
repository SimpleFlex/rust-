fn main() {
    let x: i32 = 100;
    let y: u32 = 500;
    println!("this is the x: {}", x);
    println!("this is fro the Y: {}", y);
    multiply(23);
    sentence("makuochukwu", 45, 22.0);
    let sum = add(23, 45);
    println!("the sum is: {}", sum);

   let bmi = multiplication_function(23.0, 45.0) ;
    println!("the bmi is: {}", bmi);
   

}

fn multiply(a: i32) {
    println!("the value of a is: {}", a * 2);
}

fn sentence(name: &str, age:u32, height: f32) {
    println!("My name is {}, i am {}, and my height is {} cm", name, age,height);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

//the multiplication function 
fn multiplication_function( weight_kg: f64, content_kg: f64) -> f64 {
   (weight_kg) *(content_kg * content_kg) 
}


