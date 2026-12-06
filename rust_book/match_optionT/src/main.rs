fn main() {
    fn add (x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => Some(i+1),
        }
    }
    let five = Some(5);
    let six = add(five);
    let none = add(None);


}
