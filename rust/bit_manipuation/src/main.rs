mod fundamentals;
use fundamentals::BitOperation;

fn main() {
    // let mut a = 4;
    // let mut b = 3;
    //
    // println!("a: {a}, b: {b}");
    // fundamentals::BitOperation::swap(&mut a, &mut b);
    // println!("a: {a}, b: {b}");

    // count set bits
    let count = BitOperation::count_set_bits(15);
    println!("Count: {count}");
}
