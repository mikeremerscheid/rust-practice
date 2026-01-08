// macros_tour.rs
// Run with: `rustc macros_tour.rs && ./macros_tour`

fn main() {
    step1_basic_macro();
    step2_macro_with_arguments();
    step3_macro_with_repetition();
    step4_macro_multiple_patterns();
}

// ------------------------------------------------------------
// STEP 1: Basic declarative macro
// - Simple macro without arguments
// ------------------------------------------------------------
fn step1_basic_macro() {
    println!("\nSTEP 1");

    macro_rules! say_hello {
        () => {
            println!("Hello from macro!");
        };
    }

    say_hello!();
}

// ------------------------------------------------------------
// STEP 2: Macro with arguments
// - Can take variables or expressions
// ------------------------------------------------------------
fn step2_macro_with_arguments() {
    println!("\nSTEP 2");

    macro_rules! print_sum {
        ($a:expr, $b:expr) => {
            println!("Sum = {}", $a + $b);
        };
    }

    print_sum!(5, 10);
    let x = 7;
    let y = 3;
    print_sum!(x, y);
}

// ------------------------------------------------------------
// STEP 3: Macro with repetition
// - Using `$(...),*` for variable-length input
// ------------------------------------------------------------
fn step3_macro_with_repetition() {
    println!("\nSTEP 3");

    macro_rules! print_all {
        ($($val:expr),*) => {
            $(
                println!("{}", $val);
            )*
        };
    }

    print_all!(1, 2, 3, "hello", "world");
}

// ------------------------------------------------------------
// STEP 4: Macro with multiple patterns
// - Match different input shapes
// ------------------------------------------------------------
fn step4_macro_multiple_patterns() {
    println!("\nSTEP 4");

    macro_rules! greet {
        () => {
            println!("Hello default!");
        };
        ($name:expr) => {
            println!("Hello, {}!", $name);
        };
    }

    greet!();
    greet!("Alice");
}

// ------------------------------------------------------------
// STEP 5: Hygiene and variable scopes
// - Macros create their own scope to avoid conflicts
// ------------------------------------------------------------
fn step5_macro_hygiene() {
    println!("\nSTEP 5");

    macro_rules! create_var {
        () => {
            let x = 42;
            println!("Inside macro, x = {}", x);
        };
    }

    create_var!();

    // `x` is not visible here due to macro hygiene
    // println!("{}", x); // ❌ ERROR if uncommented
}

// ------------------------------------------------------------
// STEP 6: Procedural macros (simplified example)
// - Usually defined in separate crate, so example here is conceptual
// ------------------------------------------------------------
/*
// In a separate crate, you would do:
// #[proc_macro]
// pub fn my_macro(input: TokenStream) -> TokenStream { ... }
*/
