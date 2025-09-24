pub fn foo() -> u32 {
    crate2::crate1(1)
}

pub fn bar() -> u32 {
    crate2::crate1::crate1(1)
}

pub fn baz() -> u32 {
    crate2::crate1::crate1!(1)
}
