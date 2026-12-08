fn describe( coin : Coin) -> Option<String>{
    let Coin::Quarter(state) = coin else{
        return None;
    };
    if state.existed_in(1990) {
        Some(format!("{state;?} is pretty old"))
    } else {
        Some(format!("{state:? is relatively new"))
    }
}
fn main() {

}
