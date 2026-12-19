use vstd::prelude::*;
verus! {
    fn sum_to(n: u32) -> (s: u32) {
        let mut i: u32 = 0;
        let mut s: u32 = 0;
        while i < n {
            s = s + i;
            i = i + 1;
        }
        s
    }
}