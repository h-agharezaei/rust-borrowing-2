fn main() {
    let mut my_string = String::from("This");
    append_string(&mut my_string);
    println!("{}", my_string);
    
}

fn append_string(s: &mut String) {
    s.push_str(" is a modified string.");
}