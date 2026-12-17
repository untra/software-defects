// Absence is Option<T>; you cannot forget to handle None.
fn first_word(s: &str) -> Option<&str> {
    s.split_whitespace().next()
}

match first_word("") {
    Some(w) => println!("{w}"),
    None    => println!("(empty input)"),   // exhaustive
}