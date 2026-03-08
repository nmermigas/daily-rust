fn main() {
    let mut s1 = String::from("hello");

    let len = calculate_length(&s1);


    let mut s = String::from("hello");

    // Two mutable references to a value is not allowed
    // Why? To prevent data race:
    // What is a data race? 
    // 1. Two or more pointers access the same data at the same time.
    // 2. At least one of the pointers is being used to write to the data.
    // 3. There’s no mechanism being used to synchronize access to the data.
    let r1 = &mut s;
    let r2 = &mut s;

    // How to mitigate this? With a new scope! {}

    let mut s2 = String::from("hello");

    {
        let r1 = &mut s2;
    }// r1 goes out of scope here, so we can make a new reference with no problems.

    let r2 = &mut s2;

    println!("{r1}, {r2}");

    println!("The length of '{s1}' is {len}.");
    change(&mut s1);
}

fn calculate_length(s: &String) -> usize { // s is a reference to a String
    s.len()
} // here , s goes out of scope. But because s doesnt have ownership of what it referes to, the String is not dropped
//When functions have references as parameters instead of the actual values, 
//we won’t need to return the values in order to give back ownership, because we never had ownership.

// What if we try to mofify a reference?
fn change(s: &mut String){ 
    s.push_str(", world!");
    println!("{}", s)}