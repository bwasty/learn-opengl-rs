#![macro_use]

/// Macro to get c strings from literals without runtime overhead
/// Literal must not contain any interior nul bytes!
macro_rules! c_str {
    ($literal:expr) => {
        CStr::from_bytes_with_nul_unchecked(concat!($literal, "\0").as_bytes())
    }
}

/// Get offset to struct member, similar to `offset_of` in C/C++
macro_rules! offset_of {
    ($ty:ty, $field:ident) => {
        ::std::mem::offset_of!($ty, $field)
    }
}
