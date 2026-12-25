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

    {
        let s1 = gives_ownership(); // moves return value to s1

        let s2 = String::from("hello");

        let s3 = takes_and_gives_back(s2); // s2 -> takes_and_gives_back -> s3
    } // s1 is dropped, s2 was moved to s3 so no freeing, s3 is dropped
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
} // some_string memory freed here

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
} // Nothing special

fn gives_ownership() -> String {
    let some_string = String::from("yours");

    some_string // some_string is returned and moved out
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string // a_string is returned and moved out
}
