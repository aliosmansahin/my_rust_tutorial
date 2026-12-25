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
}
