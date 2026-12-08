fn main() {
    let coin = Coin::Penny;
    let mut count = 0
    if let Coin::Quarter(state) = coin{
        println!("state quarter from {state:?}!");
    } 
    else {
        count += 1;

    }
}
