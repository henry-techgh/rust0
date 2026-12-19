use vstd::prelude::*;
verus! {
    fn clamp_add(a: u32, b: u32) -> (r: u32)
        requires a <= 100, b <= 100,
        ensures r == a + b,
    {
        a + b
    }
}