// fn main() {
//     //primitive data types in rust

//     // println!("Hello, ankush!");
//     let x: i32 = 12;
//     let y: u32 = 13;
//     println!("value of x is: {}", x);
//     println!("value of y is: {}", y);

//     //floating values
//     let z: f32 = 3.14;
//     println!("floating value is: {}", z);

//     //bool values
//     let a: bool = true;
//     println!("boolean value is: {}", a);

//     //char values
//     let b: char = 'a';
//     println!("First letter of the alphabest is: {}", b);
//     println!();




//     //compound data types in rust
//     //array, tuples, slices and strings(slice strings)

//     let num: [i32; 5] = [1,2,3,4,5];
//     println!("The numbers are: {:?}", num);
//     let fruits: [&str; 3] = ["Apple", "Banana", "Mango"];
//     println!("The fruits are: {:?}", fruits);

//     //tuple
//     let human: (String, i32 , bool) = ("Ankush".to_string(), 21, true);
//     // let human = ("Ankush",15,true);
//     println!("Features of the human is: {:?}", human);
//     let mix_tuple_types = ("Kumar", 12, true, [3,4,5,6]);
//     println!("Mixed tuple is: {:?}", mix_tuple_types);

//     //slices
//     let number_slice: &[i32] = &[1,2,3,4,5];
//     println!("My number slice is: {:?}", number_slice);
//     let animal_slice: &[&str] = &["Lion", "Tiger", "Crocodile"];
//     println!("My animal slice is: {:?}", animal_slice);
//     let book_slice: &[&String] = &[&"It".to_string(),&"Harry Potter".to_string(),&"As it Was".to_string()];
//     println!("My book names are: {:?}", book_slice);

//     //String vs String slices(&str)
//     //Strings - growable, mutable, owned string type
//     let mut stone_says: String = String::from("Hell, ");
//     stone_says.push_str("Yeah");
//     println!("Stone cold says: {}", stone_says);

//     //Slices
//     let st: String = String::from("Hello, World!");
//     let slice:&str = &st[0..5];
//     println!("Slice printed till index 4 is: {}", slice);

// }


// fn main(){
//     hello_world();
//     tell_height(182);

//     //example of an expression
//     let _x = {
//         let price = 5;
//         let qty = 6;
//         price * qty
//     };
//     println!("Result is: {}", _x);

//     println!("Function to add two numbers are: {}", add_numbers(15, 14));

//     let height:f32 = 1.6;
//     let weight:f32=78.0;
//     println!("Ankush's bmi is: {}", bmi(height, weight));
// }

// //Hoisting: can call function anywhere in your code
// fn hello_world(){
//     println!("Function to print hello world");
// }

// //you can insert inupt values
// fn tell_height(height: i32){
//     println!("My heigh is: {} cm", height); 
// }

// //function returning values
// fn add_numbers(a:i32, b:i32) -> i32{
//     a+b
// }

// //function to calculate bmi
// fn bmi(height:f32, weight:f32) -> f32{
//     weight/(height*height)
// }

//Expressions and Statements
//Expressions: Anything that returns a value
//Statements: Anything that does not return a value (like variable declarations are called as statements)

use std::arch::is_s390x_feature_detected;

fn main(){
    //Ownership, Borrowing and References

    // Ownership

    //Issue earlier
    // c, c++ -> memory management control issue 
    // garbage collector solved this issue but
    // created a new issue -> Slow Performance
    // stopping or resuming the program to collect garbage

    // What is ownership?
    //Ownership intriduced by rust to solve memory safety issues 
    // and high performance at the same time
    // Every value has a single owner [every variable
    // has one value, and it is its sole owner]


    //Mutable Reference
    // let mut _x:i32 = 5;
    // let _y: &mut i32 = &mut _x;

    // *_y += 1;

    // // println!("Value of original: {}", _x); //rust doesnt allow you to read the original while the borrow is till in use. 
    // println!("Value of y: {}", _y);


    //Struct implementation
    let mut account: BankAccount = BankAccount { 
        owner: "Alice".to_string(),
        balance: 150.55
    };

    //immutable borrow to check balance
    account.check_balance();

    //mutable borrow to withdraw
    account.withdraw(45.50);


}

struct BankAccount {
    owner: String,
    balance: f64
}

impl BankAccount {
    fn withdraw(&mut self, amount:f64){
        println!("Withdrawing {} from the account of {}", amount, self.owner);
        self.balance -=amount;
    }

    fn check_balance(&self){
        println!("Current balance in {} is {}", self.owner, self.balance);
    }
}