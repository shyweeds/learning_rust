use std::io;
fn main() {
    println!("Input the __C");
    let mut temp = String::new();
    io::stdin()
        .read_line(&mut temp)
        .expect("Failed to read line");
    let temp: u32 = temp.trim().parse().expect("temp is not purenum");

    let trans_temp = 12 * temp;
    println!("trans_temp = {trans_temp}");
}
