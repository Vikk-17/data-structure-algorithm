pub struct NewtonRhapson;

impl NewtonRhapson {
    pub fn sqrt(x: i32) -> i32 {
        if x < 2 {
            return x;
        }

        let x = x as i64;
        let mut r = x;
        while r > x/r {
            r = (r + x/r) / 2;
        }
        r as i32
    }
}
