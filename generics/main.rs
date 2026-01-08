// generics_tour.rs
// Run with: `rustc generics_tour.rs && ./generics_tour`

use std::fmt::Display;

fn main() {
    step1_generic_function();
    step2_generic_struct();
    step3_generic_enum();
    step4_generic_with_trait_bound();
    step5_multiple_type_parameters();
    step6_generic_lifetimes();
}

// ------------------------------------------------------------
// STEP 1: Generic function
// - Works with any type `T`
// ------------------------------------------------------------
fn step1_generic_function() {
    println!("\nSTEP 1");

    fn print_item<T: Display>(item: T) {
        println!("Item: {}", item);
    }

    print_item(42);
    print_item("hello");
}

// ------------------------------------------------------------
// STEP 2: Generic struct
// ------------------------------------------------------------
fn step2_generic_struct() {
    println!("\nSTEP 2");

    struct Point<T> {
        x: T,
        y: T,
    }

    let p = Point { x: 1, y: 2 };
    println!("Point: ({}, {})", p.x, p.y);

    let pf = Point { x: 1.1, y: 2.2 };
    println!("Point floats: ({}, {})", pf.x, pf.y);
}

// ------------------------------------------------------------
// STEP 3: Generic enum
// ------------------------------------------------------------
fn step3_generic_enum() {
    println!("\nSTEP 3");

    enum Option<T> {
        Some(T),
        None,
    }

    let x: Option<i32> = Option::Some(10);
    match x {
        Option::Some(v) => println!("Some value: {}", v),
        Option::None => println!("None"),
    }
}

// ------------------------------------------------------------
// STEP 4: Generic function with trait bound
// - Constrain T to types that implement Display
// ------------------------------------------------------------
fn step4_generic_with_trait_bound() {
    println!("\nSTEP 4");

    fn print_and_return<T: Display>(x: T) -> T {
        println!("Value: {}", x);
        x
    }

    let result = print_and_return("generic");
    println!("Returned: {}", result);

    // let result = print_and_return(vec![1,2,3]); // ❌ ERROR: Vec<i32> does not implement Display
}

// ------------------------------------------------------------
// STEP 5: Multiple type parameters
// ------------------------------------------------------------
fn step5_multiple_type_parameters() {
    println!("\nSTEP 5");

    struct Pair<T, U> {
        first: T,
        second: U,
    }

    let p = Pair { first: "hello", second: 10 };
    println!("Pair: ({}, {})", p.first, p.second);
}

// ------------------------------------------------------------
// STEP 6: Generics with lifetimes
// - Often used with references in structs or functions
// ------------------------------------------------------------
fn step6_generic_lifetimes() {
    println!("\nSTEP 6");

    struct Excerpt<'a, T> {
        part: &'a T,
    }

    let s = String::from("hello");
    let e = Excerpt { part: &s };
    println!("Excerpt points to: {}", e.part);
}
