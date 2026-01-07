fn main() {
    println!("Hello, world!");
    println!("I'm a Rustacean!\n");
    print!("Hey new line?");
    println!("\n");

    let name = "Jagjit Phull";
    let age = 25;
    println!("hey {} your age is {}", name,age);
    
    //Variable shadowing
    let age = 26;
    println!("hey {} your age is {}", name,age);
}
