fn main() {
    let dice_roll = 9;
    match dice_roll{
        3 => add_hat(),
        7 => remove_hat(),
        _ => (),
    }
    fn add_hat() {}
    fn remove_hat() {}
}
// " _ " placeholder is used when we
//do not any value to be binded
// it also matches with any type