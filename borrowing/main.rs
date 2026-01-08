// borrowing_tour.rs
// Run with: `rustc borrowing_tour.rs && ./borrowing_tour`

fn main() {
    step1_basic_reference();
    step2_multiple_immutable_borrows();
    step3_mutable_borrow();
    step4_mutable_vs_immutable_conflict();
    step5_scopes_allow_reborrowing();
    step6_dangling_reference_prevention();
    step7_borrowing_in_functions();
    step8_returning_references();
}

// ------------------------------------------------------------
// STEP 1: Basic reference (&)
// - A reference borrows a value without taking ownership.
// - The owner keeps responsibility for cleanup.
// ------------------------------------------------------------
fn step1_basic_reference() {
    println!("\nSTEP 1");

    let s = String::from("hello");
    let r = &s; // borrow s immutably
    println!("r = {r}, original still usable = {s}");
}

// ------------------------------------------------------------
// STEP 2: Multiple immutable borrows are allowed
// - You can read through many & borrows at the same time.
// ------------------------------------------------------------
fn step2_multiple_immutable_borrows() {
    println!("\nSTEP 2");

    let s = String::from("immutable");
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {r1}, r2 = {r2}, original = {s}");
}

// ------------------------------------------------------------
// STEP 3: Mutable borrow (&mut)
// - At most one mutable borrow at a time.
// ------------------------------------------------------------
fn step3_mutable_borrow() {
    println!("\nSTEP 3");

    let mut s = String::from("mutable");
    let r = &mut s; // borrow mutably
    r.push_str(" extended"); // modify through the reference
    println!("after mutable borrow: {r}");
}

// ------------------------------------------------------------
// STEP 4: Mutable and immutable conflict
// - You cannot have immutable and mutable borrows *at the same time*.
// - This prevents read/write races.
// ------------------------------------------------------------
fn step4_mutable_vs_immutable_conflict() {
    println!("\nSTEP 4");

    let mut s = String::from("conflict");

    let r1 = &s;
    let r2 = &s;
    // let r3 = &mut s; // ❌ ERROR if uncommented: cannot borrow `s` as mutable because it is also borrowed as immutable

    println!("r1 = {r1}, r2 = {r2}, still fine");

    // immutable borrows end here, so mutable borrow can start:
    let r3 = &mut s;
    r3.push_str(" resolved");
    println!("r3 after change: {r3}");
}

// ------------------------------------------------------------
// STEP 5: Scopes let borrows end early
// - Once a borrow is no longer used, Rust considers it out of scope.
// - This lets you borrow mutably after immutably, in sequence.
// ------------------------------------------------------------
fn step5_scopes_allow_reborrowing() {
    println!("\nSTEP 5");

    let mut s = String::from("scopes");

    {
        let r1 = &s;
        println!("inside scope: {r1}");
    } // r1 goes out of scope here

    let r2 = &mut s; // now legal, no overlap
    r2.push_str(" work");
    println!("after mutable borrow: {r2}");
}

// ------------------------------------------------------------
// STEP 6: Dangling reference prevention
// - Rust forbids returning a reference to a value that goes out of scope.
// - This prevents "dangling pointers".
// ------------------------------------------------------------
fn step6_dangling_reference_prevention() {
    println!("\nSTEP 6");

    // This would fail:
    // fn dangle() -> &String {
    //     let s = String::from("dangling");
    //     &s // ❌ ERROR: `s` does not live long enough
    // }

    // Correct way: return the owned String instead.
    fn no_dangle() -> String {
        String::from("safe")
    }

    let s = no_dangle();
    println!("returned safely: {s}");
}

// ------------------------------------------------------------
// STEP 7: Borrowing in functions
// - Pass by reference allows read-only or mutable access without moving.
// ------------------------------------------------------------
fn step7_borrowing_in_functions() {
    println!("\nSTEP 7");

    fn print_len(s: &String) {
        println!("len = {}", s.len());
    }

    fn add_suffix(s: &mut String) {
        s.push_str(" suffix");
    }

    let mut s = String::from("borrowed");
    print_len(&s); // immutable borrow
    add_suffix(&mut s); // mutable borrow
    println!("after mutation: {s}");
}

// ------------------------------------------------------------
// STEP 8: Returning references
// - Functions can return references if the data outlives the return.
// - Often seen with slices (&str, &[T]).
// ------------------------------------------------------------
fn step8_returning_references() {
    println!("\nSTEP 8");

    fn first_char(s: &str) -> &str {
        &s[..1] // slice: borrow of the first byte
    }

    let word = String::from("Rust");
    let ch = first_char(&word);
    println!("first char of {word} is {ch}");
}
