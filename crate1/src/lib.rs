pub fn crate1(x: u32) -> u32 {
    x + 1
}

#[macro_export]
macro_rules! crate1 {
    ($x:expr) => {
        $x + 1
    };
}

pub fn crate1a(x: u32) -> u32 {
    x + 2
}

//pub mod crate1 {}
