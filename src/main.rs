fn main() {
    let answer = faren_to_cel(70);
    println!("The answer is: {}" , answer);
}

fn faren_to_cel(f:i32) -> i32{
    // not the most readable code (:
    (f-30)/2
}
