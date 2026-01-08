// ownership_tour.rs
// Run with: `rustc ownership_tour.rs && ./ownership_tour`

use std::rc::Rc;

fn main() {
    step1_move_vs_copy();
    step2_move_vs_clone();
    step3_functions_take_and_return();
    step4_immutable_borrow();
    step5_mutable_borrow_rules();
    step6_string_slices();
    step7_struct_fields_and_partial_moves();
    step8_vectors_and_iteration();
    step9_scope_and_drop();
    step10_shared_ownership_with_rc();
}

// ------------------------------------------------------------
// STEP 1: Move vs. Copy
// - Types with the Copy trait (e.g., integers) are duplicated on assignment.
// - Types without Copy (e.g., String) move ownership on assignment.
// ------------------------------------------------------------
fn step1_move_vs_copy() {
    println!("\nSTEP 1");

    // Copy type: i32 is Copy. Both x and y are usable after assignment.
    let x: i32 = 10;
    let y = x; // copies the bits
    println!("x = {x}, y = {y}"); // both valid

    // Move type: String is NOT Copy. Assignment moves ownership.
    let s1 = String::from("hello");
    let s2 = s1; // move: s1 is now invalid
    println!("s2 = {s2}");
    // println!("s1 = {s1}"); // ❌ ERROR if uncommented: borrow of moved value
}

// ------------------------------------------------------------
// STEP 2: Clone (deep copy for heap-owned data)
// - Use .clone() to explicitly duplicate owned heap data like String.
// ------------------------------------------------------------
fn step2_move_vs_clone() {
    println!("\nSTEP 2");

    let s1 = String::from("data");
    let s2 = s1.clone(); // deep copy of the heap buffer
    println!("s1 = {s1}, s2 = {s2}"); // both valid
}

// ------------------------------------------------------------
// STEP 3: Ownership across function boundaries
// - Passing by value moves ownership.
// - A function can return ownership back to the caller.
// ------------------------------------------------------------
fn step3_functions_take_and_return() {
    println!("\nSTEP 3");

    let s = String::from("owned by main");
    takes_ownership(s); // s moved into function
    // println!("{}", s); // ❌ ERROR if uncommented: s was moved

    let t = gives_ownership(); // function returns ownership
    println!("got back: {t}");
}

fn takes_ownership(s: String) {
    println!("in takes_ownership: {s}"); // dropped here at end of scope
}

fn gives_ownership() -> String {
    String::from("returned to caller")
}

// ------------------------------------------------------------
// STEP 4: Immutable borrowing (&T)
// - Borrow lets a function read without taking ownership.
// - You can have multiple immutable borrows concurrently.
// ------------------------------------------------------------
fn step4_immutable_borrow() {
    println!("\nSTEP 4");

    let s = String::from("borrow me");
    let len = length_of(&s); // &String: borrow immutably
    let also_len = length_of(&s); // multiple immutable borrows allowed
    println!("len={len}, also_len={also_len}, original still usable: {s}");
}

fn length_of(s: &String) -> usize {
    s.len()
}

// ------------------------------------------------------------
// STEP 5: Mutable borrowing (&mut T) rules
// - At most ONE mutable borrow at a time.
// - No immutable borrows may coexist with a mutable borrow.
// ------------------------------------------------------------
fn step5_mutable_borrow_rules() {
    println!("\nSTEP 5");

    let mut s = String::from("start");
    push_world(&mut s); // &mut borrow for mutation
    println!("after push_world: {s}");

    // Only one mutable borrow at a time:
    let r1 = &mut s;
    r1.push_str(" + r1");
    // let r2 = &mut s; // ❌ ERROR if uncommented: cannot borrow `s` as mutable more than once at a time
    // r2.push_str(" + r2");

    // End r1's use before making a new mutable borrow:
    println!("using r1: {r1}");
    // r1 no longer used after this line; new mutable borrow is OK:
    let r2 = &mut s;
    r2.push_str(" + r2");
    println!("using r2: {r2}");

    // No mixing of &mut and & at the same time:
    // let m = &mut s;
    // let i = &s; // ❌ ERROR if uncommented: cannot borrow as immutable while mutable borrow exists
}

fn push_world(s: &mut String) {
    s.push_str(" + world");
}

// ------------------------------------------------------------
// STEP 6: String slices (&str) borrow a view into data
// - Slices are borrowed ranges; they do not own data.
// - Return &str from &String or &str to avoid moving/allocating.
// ------------------------------------------------------------
fn step6_string_slices() {
    println!("\nSTEP 6");

    let mut s = String::from("hello world");
    let word = first_word(&s); // &str slice into s
    println!("first word: {word}");

    // Borrowing rules stop mutation that would invalidate active slices:
    // s.clear(); // ❌ ERROR if uncommented: cannot mutate while `word` slice exists
    // println!("{word}");

    // End of `word`'s use; now mutation is permitted:
    // (Rust considers `word` no longer used after the last use above.)
    s.clear();
    s.push_str("reset ok");
    println!("after clear/reset: {s}");
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    &s[..]
}

// ------------------------------------------------------------
// STEP 7: Struct fields and partial moves
// - Moving a non-Copy field out of a struct partially moves the struct.
// - After a partial move, you cannot use the whole struct, but you can
//   still use the fields that remain (if you access them directly).
// ------------------------------------------------------------
#[derive(Debug)]
struct User {
    name: String, // move type
    age: u32,     // Copy type
}

fn step7_struct_fields_and_partial_moves() {
    println!("\nSTEP 7");

    let mut u = User {
        name: String::from("Ada"),
        age: 42,
    };

    // Borrow a field (does not move):
    let name_ref = &u.name;
    println!("borrowed name: {name_ref}, struct still usable: {:?}", u);

    // Move a field out:
    let moved_name = u.name; // moves the String out of `u`
    println!("moved_name: {moved_name}");
    // println!("{:?}", u); // ❌ ERROR if uncommented: `u` partially moved; cannot use whole struct
    // But you can still use remaining fields directly:
    println!("remaining field still accessible directly: age={}", u.age);

    // You could put a new value back to make `u` whole again:
    u.name = String::from("Grace");
    println!("struct usable again: {:?}", u);
}

// ------------------------------------------------------------
// STEP 8: Vectors, iteration, and ownership
// - `for x in v` moves elements (and usually `v` becomes unusable).
// - Use `v.iter()` to borrow immutably, `v.iter_mut()` to borrow mutably.
// ------------------------------------------------------------
fn step8_vectors_and_iteration() {
    println!("\nSTEP 8");

    // Moving elements:
    let v_move = vec![String::from("a"), String::from("b")];
    for s in v_move {
        println!("moved element: {s}");
    }
    // println!("{:?}", v_move); // ❌ ERROR if uncommented: v_move was moved into the loop

    // Borrowing elements immutably:
    let v_borrow = vec![String::from("x"), String::from("y")];
    for s in v_borrow.iter() {
        // &String
        println!("borrowed element: {s}");
    }
    println!("vector still usable after iter(): len={}", v_borrow.len());

    // Borrowing elements mutably:
    let mut v_mut = vec![String::from("hi"), String::from("there")];
    for s in v_mut.iter_mut() {
        s.push_str("!");
    }
    println!("after iter_mut: {:?}", v_mut);
}

// ------------------------------------------------------------
// STEP 9: Scope and drop (RAII)
// - When a value goes out of scope, its destructor (`drop`) runs automatically.
// - Ownership is tied to lexical scopes.
// ------------------------------------------------------------
fn step9_scope_and_drop() {
    println!("\nSTEP 9");

    {
        let s = String::from("scoped");
        println!("in inner scope: {s}");
        // `s` is dropped here automatically at the end of the block.
    }

    println!("inner `s` is out of scope here");
}

// ------------------------------------------------------------
// STEP 10: Shared ownership with Rc<T> (single-threaded)
// - Rc<T> enables multiple owners of read-only data at runtime.
// - Cloning an Rc<T> increases the reference count; data is dropped
//   when the last Rc<T> goes out of scope.
// ------------------------------------------------------------
fn step10_shared_ownership_with_rc() {
    println!("\nSTEP 10");

    let a: Rc<String> = Rc::new(String::from("shared"));
    println!("strong_count after a: {}", Rc::strong_count(&a));

    let b = Rc::clone(&a); // increments strong count
    println!("strong_count after b: {}", Rc::strong_count(&a));

    {
        let c = Rc::clone(&a);
        println!("strong_count after c: {}", Rc::strong_count(&a));
        println!("use c: {}", c);
        // c dropped here
    }

    println!("strong_count after c dropped: {}", Rc::strong_count(&a));
    println!("a and b still point to: {}", a);
    println!("b also sees: {}", b);
}
