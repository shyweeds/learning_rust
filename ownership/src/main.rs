fn main() {
    let s1 = String::from("hello");
    let (s2, len) = calculate_lenth(s1);
    println!("the length of '{s2}' is {len}.");
}
fn calculate_lenth(s: String) -> (String, usize) {
    let lenth = s.len();
    (s, lenth)
}
