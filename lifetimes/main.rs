// lifetimes_tour.rs
// Run with: `rustc lifetimes_tour.rs && ./lifetimes_tour`

fn main() {
    step1_reference_lifetimes();
    step2_function_needs_lifetime_annotation();
    step3_lifetime_annotations_in_functions();
    step4_structs_with_references();
    step5_methods_with_lifetimes();
    step6_static_lifetime();
    step7_multiple_lifetimes();
}

// ------------------------------------------------------------
// STEP 1: Reference lifetimes are tied to scope
// - A reference cannot outlive the value it points to.
// ------------------------------------------------------------
fn step1_reference_lifetimes() {
    println!("\nSTEP 1");

    let r;
    {
        let x = 5;
        r = &x;
        // println!("r = {r}"); // ❌ ERROR if uncommented: `x` does not live long enough
    }
    // r is invalid here; x was dropped
}

// ------------------------------------------------------------
// STEP 2: Functions with references sometimes need explicit lifetimes
// - When a function takes and returns references, the compiler
//   needs to know how they relate.
// ------------------------------------------------------------
fn step2_function_needs_lifetime_annotation() {
    println!("\nSTEP 2");

    // This would fail without lifetime annotation:
    // fn longest(x: &str, y: &str) -> &str {
    //     if x.len() > y.len() { x } else { y }
    // }
    // ❌ ERROR: missing lifetime specifier

    println!("We’ll fix this in Step 3.");
}

// ------------------------------------------------------------
// STEP 3: Lifetime annotations in functions
// - `'a` is a generic lifetime parameter. It tells the compiler:
//   "the returned reference will live at least as long as the
//    shorter of the two input references."
// ------------------------------------------------------------
fn step3_lifetime_annotations_in_functions() {
    println!("\nSTEP 3");

    fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
        if x.len() > y.len() { x } else { y }
    }

    let s1 = String::from("abcd");
    let s2 = String::from("xyz");
    let result = longest(&s1, &s2);
    println!("longest string: {result}");
}

// ------------------------------------------------------------
// STEP 4: Structs holding references
// - If a struct stores references, the struct needs a lifetime
//   parameter to show that it cannot outlive its borrowed data.
// ------------------------------------------------------------
fn step4_structs_with_references() {
    println!("\nSTEP 4");

    struct Excerpt<'a> {
        part: &'a str,
    }

    let text = String::from("Rust makes you think about time.");
    let first_sentence = text.split('.').next().unwrap();
    let e = Excerpt { part: first_sentence };
    println!("Excerpt: {}", e.part);
}

// ------------------------------------------------------------
// STEP 5: Methods with lifetimes
// - When implementing methods on structs with references, you
//   usually just reuse the struct’s lifetime parameter.
// ------------------------------------------------------------
fn step5_methods_with_lifetimes() {
    println!("\nSTEP 5");

    struct Excerpt<'a> {
        part: &'a str,
    }

    impl<'a> Excerpt<'a> {
        fn announce_and_return(&self, announcement: &str) -> &str {
            println!("Attention please: {announcement}");
            self.part
        }
    }

    let text = String::from("Method demo");
    let e = Excerpt { part: &text };
    let r = e.announce_and_return("look here");
    println!("Result from method: {r}");
}

// ------------------------------------------------------------
// STEP 6: 'static lifetime
// - A reference with `'static` lifetime is valid for the entire
//   duration of the program. String literals have 'static lifetime.
// ------------------------------------------------------------
fn step6_static_lifetime() {
    println!("\nSTEP 6");

    let s: &'static str = "I live for the whole program";
    println!("{s}");
}

// ------------------------------------------------------------
// STEP 7: Multiple lifetimes
// - Different references can have different lifetimes.
// - You can use multiple lifetime parameters to be explicit.
// ------------------------------------------------------------
fn step7_multiple_lifetimes() {
    println!("\nSTEP 7");

    fn first<'a, 'b>(x: &'a str, _y: &'b str) -> &'a str {
        // returns x; must live as long as 'a
        x
    }

    let s1 = String::from("first");
    let s2 = String::from("second");
    let r = first(&s1, &s2);
    println!("first string: {r}");
}
