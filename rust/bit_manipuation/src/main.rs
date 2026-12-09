// use self::divide_numbers::DivideNumbers;
// mod divide_numbers;
mod subsets;
use subsets::Subsets;
// mod fundamentals;
// use fundamentals::BitOperation;

fn main() {
    // let mut a = 4;
    // let mut b = 3;
    //
    // println!("a: {a}, b: {b}");
    // fundamentals::BitOperation::swap(&mut a, &mut b);
    // println!("a: {a}, b: {b}");

    // count set bits
    // let count = BitOperation::count_set_bits(15);
    // println!("Count: {count}");

    // bit flips
    // let counts = BitOperation::min_bit_flips(3, 4);
    // println!("Count: {counts}");

    // xor for a range
    // let result = BitOperation::xor_number_range(4, 8);
    // println!("result: {result}");

    // Xor in vector
    // let result = BitOperation::single_number_1(vec![2, 2, 1]);
    // let result = BitOperation::single_number_1(vec![4, 1, 2, 1, 2]);
    // println!("Result: {result}");

    // Divide two numbers
    // let divisor = -1;
    // let dividend = -2147483648;
    // let result = DivideNumbers::divide(dividend, divisor);
    // println!("{result}");

    // subsets
    let subsets = Subsets::subsets(vec![1, 2, 3]);
    println!("Subset: {:?}", subsets);
}
