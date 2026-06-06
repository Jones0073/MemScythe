pub trait ScanValue: Copy + PartialEq + PartialOrd + std::fmt::Debug + Sized + 'static {
    const SIZE: usize;

    fn from_ne_bytes(bytes: &[u8]) -> Option<Self>;

    fn write_ne_bytes(self, out: &mut [u8]) -> Option<()>;

    fn to_ne_bytes(self) -> Vec<u8> {
        let mut out = vec![0u8; Self::SIZE];
        self.write_ne_bytes(&mut out)
            .expect("buffer was created with the correct size");
        out
    }
}

macro_rules! impl_scan_value_for_bytes {
    ($($ty:ty),* $(,)?) => {
        $(
            impl ScanValue for $ty {
                const SIZE: usize = std::mem::size_of::<$ty>();

                fn from_ne_bytes(bytes: &[u8]) -> Option<Self> {
                    let bytes: [u8; std::mem::size_of::<$ty>()] = bytes.try_into().ok()?;
                    Some(<$ty>::from_ne_bytes(bytes))
                }

                fn write_ne_bytes(self, out: &mut [u8]) -> Option<()> {
                    if out.len() != Self::SIZE {
                        return None;
                    }

                    out.copy_from_slice(&<$ty>::to_ne_bytes(self));
                    Some(())
                }
            }
        )*
    };
}

impl_scan_value_for_bytes!(
    i8, i16, i32, i64, i128, isize,
    u8, u16, u32, u64, u128, usize,
    f32, f64,
);