// borrow_checker_tour.rs
// Run with: `rustc borrow_checker_tour.rs && ./borrow_checker_tour`

fn main() {
    step1_unique_mutable_borrow();
    step2_no_mutable_and_immutable_together();
    step3_scope_ends_free_borrow();
    step4_dangling_reference_blocked();
    step5_returning_references_safely();
    step6_partial_borrows();
    step7_iterating_and_mutating_conflict();
}

// ------------------------------------------------------------
// STEP 1: Only one mutable borrow allowed at a time
// ------------------------------------------------------------
fn step1_unique_mutable_borrow() {
    println!("\nSTEP 1");

    let mut s = String::from("hello");

    let r1 = &mut s;
    r1.push_str(" world");
    println!("r1 = {r1}");

    // let r2 = &mut s; // ❌ ERROR if uncommented: cannot borrow `s` as mutable more than once
}

// ------------------------------------------------------------
// STEP 2: Immutable and mutable cannot coexist
// - Prevents a read/write race: nobody can read while someone else writes.
// ------------------------------------------------------------
fn step2_no_mutable_and_immutable_together() {
    println!("\nSTEP 2");

    let mut s = String::from("conflict");

    let r1 = &s;
    let r2 = &s;
    println!("immutable borrows ok: {r1}, {r2}");

    // let r3 = &mut s; // ❌ ERROR if uncommented: cannot borrow as mutable while immutable borrow exists
}

// ------------------------------------------------------------
// STEP 3: Borrow checker tracks *scope of usage*, not just declaration
// - Once a reference is no longer used, the borrow ends,
//   and a new borrow may begin.
// ------------------------------------------------------------
fn step3_scope_ends_free_borrow() {
    println!("\nSTEP 3");

    let mut s = String::from("scope");

    let r1 = &s;
    println!("use r1: {r1}"); // last use of r1

    // r1 is no longer used after this point,
    // so the borrow checker allows a mutable borrow now:
    let r2 = &mut s;
    r2.push_str(" extended");
    println!("r2 after change: {r2}");
}

// ------------------------------------------------------------
// STEP 4: Borrow checker prevents dangling references
// - References cannot outlive the values they point to.
// ------------------------------------------------------------
fn step4_dangling_reference_blocked() {
    println!("\nSTEP 4");

    // fn dangle() -> &String {
    //     let s = String::from("temp");
    //     &s // ❌ ERROR if uncommented: `s` does not live long enough
    // }

    fn no_dangle() -> String {
        String::from("safe return")
    }

    let s = no_dangle();
    println!("no_dangle result: {s}");
}

// ------------------------------------------------------------
// STEP 5: Returning references safely with lifetimes
// - Borrow checker enforces that the return reference cannot outlive inputs.
// ------------------------------------------------------------
fn step5_returning_references_safely() {
    println!("\nSTEP 5");

    fn first<'a>(s1: &'a str, _s2: &'a str) -> &'a str {
        s1
    }

    let a = String::from("abc");
    let b = String::from("xyz");
    let r = first(&a, &b);
    println!("safe return: {r}");
}

// ------------------------------------------------------------
// STEP 6: Partial borrows
// - The borrow checker understands that fields can be borrowed separately.
// ------------------------------------------------------------
fn ste
