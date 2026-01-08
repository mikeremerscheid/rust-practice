// traits_tour.rs
// Run with: `rustc traits_tour.rs && ./traits_tour`

use std::fmt::Display;

fn main() {
    step1_basic_trait();
    step2_trait_bound_in_function();
    step3_default_implementation();
    step4_multiple_traits();
    step5_trait_objects();
    step6_generic_structs_with_traits();
}

// ------------------------------------------------------------
// STEP 1: Basic trait definition and implementation
// ------------------------------------------------------------
fn step1_basic_trait() {
    println!("\nSTEP 1");

    // Define a trait
    trait Summary {
        fn summarize(&self) -> String;
    }

    struct Article {
        headline: String,
        author: String,
    }

    impl Summary for Article {
        fn summarize(&self) -> String {
            format!("{} by {}", self.headline, self.author)
        }
    }

    let a = Article { headline: String::from("Rust Traits"), author: String::from("Alice") };
    println!("Article summary: {}", a.summarize());
}

// ------------------------------------------------------------
// STEP 2: Trait bounds in functions
// - Restrict a function to accept types implementing a trait
// ------------------------------------------------------------
fn step2_trait_bound_in_function() {
    println!("\nSTEP 2");

    trait Summarizable {
        fn summarize(&self) -> String;
    }

    struct Post { content: String }
    impl Summarizable for Post {
        fn summarize(&self) -> String { self.content.clone() }
    }

    // Trait bound using `impl Trait` syntax
    fn notify(item: &impl Summarizable) {
        println!("Breaking news: {}", item.summarize());
    }

    let post = Post { content: String::from("Rust is powerful") };
    notify(&post);
}

// ------------------------------------------------------------
// STEP 3: Default trait implementations
// ------------------------------------------------------------
fn step3_default_implementation() {
    println!("\nSTEP 3");

    trait Summary {
        fn summarize(&self) -> String {
            String::from("(Read more...)") // default implementation
        }
    }

    struct Tweet {
        username: String,
        content: String,
    }

    impl Summary for Tweet {} // uses default implementation

    let t = Tweet { username: String::from("bob"), content: String::from("Hello") };
    println!("Tweet summary: {}", t.summarize());
}

// ------------------------------------------------------------
// STEP 4: Multiple traits and trait bounds
// ------------------------------------------------------------
fn step4_multiple_traits() {
    println!("\nSTEP 4");

    fn notify_all<T: Display + Clone>(item: T) {
        println!("Item: {}", item);
        let _copy = item.clone();
    }

    let x = String::from("Hello traits");
    notify_all(x);
}

// ------------------------------------------------------------
// STEP 5: Trait objects (dynamic dispatch)
// - Use `dyn Trait` to store heterogeneous types
// ------------------------------------------------------------
fn step5_trait_objects() {
    println!("\nSTEP 5");

    trait Animal {
        fn speak(&self);
    }

    struct Dog;
    struct Cat;

    impl Animal for Dog {
        fn speak(&self) { println!("Woof!"); }
    }
    impl Animal for Cat {
        fn speak(&self) { println!("Meow!"); }
    }

    // Trait objects in a vector
    let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];

    for a in animals.iter() {
        a.speak(); // calls the concrete implementation
    }
}

// ------------------------------------------------------------
// STEP 6: Generic structs with trait bounds
// ------------------------------------------------------------
fn step6_generic_structs_with_traits() {
    println!("\nSTEP 6");

    struct Pair<T> {
        x: T,
        y: T,
    }

    impl<T: Display + PartialOrd> Pair<T> {
        fn cmp_display(&self) {
            if self.x >= self.y {
                println!("x is larger: {}", self.x);
            } else {
                println!("y is larger: {}", self.y);
            }
        }
    }

    let p = Pair { x: 10, y: 20 };
    p.cmp_display();
}
