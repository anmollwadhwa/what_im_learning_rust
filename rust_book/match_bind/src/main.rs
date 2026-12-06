#[derive(Debug)]
enum USstate{
    NY,
    LA,
    Cali,
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(USstate),
}

fn value(coin:Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state)=> {
            println!("state quarter from {state:?}!");
            25
        }
    }
}

fn main() {
    value(Coin::Quarter(USstate::NY));
}
