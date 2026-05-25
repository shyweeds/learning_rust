use std::io;
fn foo(a: i32) -> i32 {
    if a == 1 {
        return 0;
    } else if a == 2 {
        return 1;
    }
    return foo(a - 1) + foo(a - 2);
}
fn main() {
    println!("input the number");
    let mut a = String::new();
    io::stdin().read_line(&mut a).expect("Canot read the line");
    let a: i32 = a.trim().parse().expect("Cannot trans the a to u32");
    println!("foo({a})={}", foo(a));
}
