fn main() {
    let refer_to_nothing = dangle();
}
fn dangle() -> &String {
    let s = String::from("hello");
    &s
}
