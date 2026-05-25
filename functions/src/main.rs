fn main() {
    let a = five();
    println!("five() = {a}");
    foo(5, 'q');
}
// hello world! i am the comment
fn five() -> i32 {
    5 + 1
}
fn foo(x: i32, happy: char) {
    println!("x = {x},happy = {happy}");
}
