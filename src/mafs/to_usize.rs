pub trait ToUsize {
    fn to_usize(self) -> usize;
}


macro_rules! impl_to_usize {
    ($($t:ty),*) => {
        $(impl ToUsize for $t {
            fn to_usize(self) -> usize { self as usize }
        })*
    };
}

impl_to_usize!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);