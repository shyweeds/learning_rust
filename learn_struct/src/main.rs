struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,
        email: email,
        sign_in_count: 1,
    }
}
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);
struct AlwaysEqual;
fn main() {
    let subject = AlwaysEqual;
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    let Point(x, y, z) = origin;
    println!("x = {x},y = {y}, z = {z}");
    let user1 = User {
        active: true,
        username: String::from("shyweeds"),
        email: String::from("123@123.com"),
        sign_in_count: 1,
    };

    let user2 = User {
        email: String::from("456@456.com"),
        ..user1
    };
}
