#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

//just like the function member?
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn none_zero_width(&self) -> bool {
        self.width > 0
    }
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}
fn main() {
    let scale = 2;
    let abc = Rectangle::square(100);
    let rect1 = Rectangle {
        width: 40,
        height: 30,
    };
    let rect2 = Rectangle {
        width: 50,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 30,
        height: 20,
    };
    println!("Can rect1 hold rect2? {}", rect1.can_hold(&rect2));
    println!("Can rect2 hold rect3? {}", rect2.can_hold(&rect3));
}
