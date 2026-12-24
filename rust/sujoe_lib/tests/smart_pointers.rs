#[cfg(test)]
#[test]
pub fn test_box() {
    let x = 5;
    let y = Box::new(x);
    try_box(&y);
    try_i32(*y);
    try_i32p(&*y);
    {
        let z = &y;
    }
    println!("y is {}",  y);
}

fn try_box(y: &Box<i32>) {
    println!("y is {}",  y);
}

fn try_i32p(y: &i32) {
    println!("y is {}",  y);
}

fn try_i32(y: i32) {
    println!("y is {}",  y);
}
