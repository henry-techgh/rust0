use vstd::prelude::*;
verus! {
    fn div_or_unwrap(a: u32, b: u32) -> u32 {
        let x = Some(a / b).unwrap();
        x
    }
}