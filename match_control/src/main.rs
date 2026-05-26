use std::fmt::format;

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
}
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
        }
    }
}
fn describe_state_quarter(coin: Coin) -> Option<String> {
    let Coin::Quarter(sta) = coin else {
        return None;
    };
    if sta.existed_in(1900) {
        Some(format!("{sta:?} is pretty old, for America!"))
    } else {
        Some(format!("{sta:?} is relatively new."))
    }
}
fn main() {
    let money = Coin::Quarter(UsState::Alabama);
    let abc = None;
    println!("plus_one = {:?}", plus_one(abc));
    let dice_roll = 0;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        other => move_player(other),
    }
    println!("{:?}", describe_state_quarter(money));
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => reroll(),
    }
    //    let mut count = 0;
    //    if let Coin::Quarter(sta) = money {
    //        println!("State quarter from {sta:?}!");
    //    } else {
    //        count += 1;
    //    }
}
fn add_fancy_hat() {}
fn reroll() {}
fn remove_fancy_hat() {}
fn move_player(num_spaces: u8) {}
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => {
            println!("fuck it");
            111
        }
        Coin::Quarter(fuckit) => {
            println!("fuckit = {fuckit:?}");
            123
        }
    }
}
