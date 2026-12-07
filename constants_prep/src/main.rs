// Constants in Rust
// - Declared with `const`, never `let`
// - ALWAYS immutable: `mut` is not allowed with const
// - Type annotation is REQUIRED (no type inference)
// - Name in SCREAMING_SNAKE_CASE by convention
// - Value must be known at COMPILE time (no function results at runtime)
// - Can be declared in any scope, including global scope (outside main)

// Global constants: usable in every function of this file
const MAX_POINTS: u32 = 100_000; // underscores just make big numbers readable
const PI: f64 = 3.14159;
const APP_NAME: &str = "Constants Prep";

// Constant built from other constants (still compile-time, so allowed)
const SECONDS_IN_MINUTE: u32 = 60;
const SECONDS_IN_HOUR: u32 = SECONDS_IN_MINUTE * 60;
const SECONDS_IN_DAY: u32 = SECONDS_IN_HOUR * 24;

// Constants can be arrays or tuples too
const WEEKDAYS: [&str; 5] = ["Mon", "Tue", "Wed", "Thu", "Fri"];
const ORIGIN: (i32, i32) = (0, 0);

// A constant can be used as an array size, which a `let` variable cannot
const ARRAY_SIZE: usize = 3;

// const fn: a function that can run at compile time, so its result can be a const
const fn square(n: u32) -> u32 {
    n * n
}
const SQUARE_OF_TEN: u32 = square(10);

// static vs const
// - const:  the value is copied (inlined) everywhere it is used, no fixed memory address
// - static: one fixed memory location for the whole program run
static GREETING: &str = "Hello from a static!";

fn main() {
    println!("App name: {}", APP_NAME);
    println!("Max points: {}", MAX_POINTS);
    println!();

    // 1. Using a constant in a calculation
    let radius: f64 = 2.0;
    let area = PI * radius * radius;
    println!("Area of circle with radius {} is: {}", radius, area);
    println!();

    // 2. Constants built from other constants
    println!("Seconds in a minute: {}", SECONDS_IN_MINUTE);
    println!("Seconds in an hour: {}", SECONDS_IN_HOUR);
    println!("Seconds in a day: {}", SECONDS_IN_DAY);
    println!();

    // 3. Compound constants
    println!("Weekdays: {:?}", WEEKDAYS);
    println!("Origin point: {:?}", ORIGIN);
    println!();

    // 4. Constant as array size
    let scores: [i32; ARRAY_SIZE] = [90, 85, 77];
    println!("Scores (size {}): {:?}", ARRAY_SIZE, scores);
    println!();

    // 5. Local constant: lives only inside main
    const LOCAL_LIMIT: i32 = 50;
    println!("Local limit inside main: {}", LOCAL_LIMIT);
    println!();

    // 6. const fn result
    println!("Square of 10 (computed at compile time): {}", SQUARE_OF_TEN);
    println!();

    // 7. static
    println!("{}", GREETING);
    println!();

    // 8. Constants are visible inside other functions too
    show_max_points();
    println!();

    // 9. const vs immutable let vs mut let
    let a = 5; // immutable variable: type inferred, value can come from runtime
    let mut b = 10; // mutable variable
    b += a;
    println!("let a = {}, let mut b = {}", a, b);

    // Shadowing works for `let`...
    let a = a * 2;
    println!("Shadowed a: {}", a);

    // ...but NOT for const. Uncomment any line below to see the compiler error:
    // const LOCAL_LIMIT: i32 = 60;         // error: LOCAL_LIMIT is defined twice in this scope
    // const NO_TYPE = 10;                  // error: missing type for `const` item
    // const mut COUNTER: i32 = 0;          // error: const cannot be mutable
    // MAX_POINTS = 200;                    // error: invalid left-hand side of assignment
    // const RUNTIME: u32 = get_number();   // error: not a const fn, so it can't run at compile time
}

fn show_max_points() {
    println!("Inside another function, MAX_POINTS is still: {}", MAX_POINTS);
}

// Quick revision table
// | Feature              | const             | let           | let mut        |
// |----------------------|-------------------|---------------|----------------|
// | Can change value     | No                | No            | Yes            |
// | Type annotation      | Required          | Optional      | Optional       |
// | Global scope allowed | Yes               | No            | No             |
// | Value known at       | Compile time      | Runtime       | Runtime        |
// | Redeclare same name  | No (same scope)   | Yes (shadow)  | Yes (shadow)   |
// | Naming convention    | UPPER_SNAKE_CASE  | snake_case    | snake_case     |
