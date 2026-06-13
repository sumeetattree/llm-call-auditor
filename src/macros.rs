/// Generate `impl TryFrom<&serde_json::Value> for T` with the type name in the error message.
///
/// ```no_run
/// impl_try_from_json!(ref Person);  // implements TryFrom<&serde_json::Value>
/// ```
#[macro_export]
macro_rules! impl_try_from_json {
    (ref $ty:ty) => {
        impl TryFrom<&::serde_json::Value> for $ty {
            type Error = ::serde_json::Error;

            #[inline]
            fn try_from(v: &::serde_json::Value) -> Result<Self, Self::Error> {
                <$ty>::deserialize(v).map_err(|e| {
                    ::serde::ser::Error::custom(__error_msg!($ty, e))
                })
            }
        }
    };
}
/// Generate `impl TryFrom<&[u8]> for T` with the type name in the error message.
///
/// ```no_run
/// impl_try_from_vec!(ref Person);  // implements TryFrom<&[u8]>
/// ```
#[macro_export]
macro_rules! impl_try_from_vec {
    (ref $ty:ty) => {
        impl TryFrom<&[u8]> for $ty {
            type Error = ::serde_json::Error;

            #[inline]
            fn try_from(v: &[u8]) -> Result<Self, Self::Error> {
                serde_json::from_slice::<$ty>(v).map_err(|e| {
                    ::serde::ser::Error::custom(__error_msg!($ty, e))
                })
            }
        }
    };
}

macro_rules! __error_msg {
    ($ty:ty, $e:expr) => {
        ::std::format!(
            "invalid shape for `{}`: {:#?}",
            ::std::stringify!($ty),
            $e
        )
    };
}
