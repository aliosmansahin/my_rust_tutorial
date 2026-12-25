fn main() {
    {
        let _s = "hello"; // literal, valid
    } // s is invalid here

    {
        let mut s = String::from("hello");
        s.push_str(", world");

        println!("{s}");
    } // s is invalid here, and freed

    {
        let s1 = String::from("hello");
        let s2 = s1; // s1 moved into s2, pointer to the string is the same, therefore s1 is invalid from now

        // println!("{s1}");
    }

    {
        let x = 5;
        let y = x; // copied x, x is valid too
    }

    {
        let s = String::from("hello");

        takes_ownership(s); // Takes ownership and s is no longer valid

        let x = 5;

        makes_copy(x); // Makes copy of x and x is also valid too
    }
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
} // some_string memory freed here

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
} // Nothing special
