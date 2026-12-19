use vstd::prelude::*;
verus! {
    fn nested_sum(n: u32) -> (s: u32) {
        let mut i: u32 = 0;
        let mut s: u32 = 0;
        // invariant 这是注释，不能被当成有效规约
        while i < n {
            s = s + i;
            i = i + 1;
        }
        s
    }
}
