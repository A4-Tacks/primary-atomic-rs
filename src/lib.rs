#![no_std]
#![doc = include_str!("../README.md")]
#![allow(clippy::partialeq_ne_impl)]
#![cfg_attr(docsrs, feature(doc_cfg))]

use core::{
    sync::atomic::{self, Ordering},
    ops::*,
    fmt::{self, Formatter},
    hash::Hash,
    convert::*,
    str::FromStr,
    iter::{Product, Sum}
};

macro_rules! impl_binops {
    ($prim:ty, $wrap:ty, {
        $(
            $Add:ident :: $add:ident
            $(/ $AddAssign:ident :: $add_assign:ident)?
        );+ $(;)?
    }) => {
        $(
            impl<T> $Add<T> for $wrap where $prim: $Add<T> {
                type Output = <$prim as $Add<T>>::Output;

                fn $add(self, rhs: T) -> Self::Output {
                    self.get().$add(rhs)
                }
            }
            impl<T> $Add<T> for &$wrap where for<'a> $prim: $Add<T> {
                type Output = <$prim as $Add<T>>::Output;

                fn $add(self, rhs: T) -> Self::Output {
                    self.get().$add(rhs)
                }
            }
            impl $Add<$wrap> for $prim {
                type Output = <$prim as $Add<$prim>>::Output;

                fn $add(self, rhs: $wrap) -> Self::Output {
                    self.$add(rhs.get())
                }
            }
            impl $Add<&$wrap> for $prim {
                type Output = <$prim as $Add<$prim>>::Output;

                fn $add(self, rhs: &$wrap) -> Self::Output {
                    self.$add(rhs.get())
                }
            }
            impl $Add<$wrap> for &$prim {
                type Output = <$prim as $Add<$prim>>::Output;

                fn $add(self, rhs: $wrap) -> Self::Output {
                    self.$add(rhs.get())
                }
            }
            impl $Add<&$wrap> for &$prim {
                type Output = <$prim as $Add<$prim>>::Output;

                fn $add(self, rhs: &$wrap) -> Self::Output {
                    self.$add(rhs.get())
                }
            }
            const _: () = {
                const fn _check<T, U>() where T: $Add<U>, U: $Add<T> {}
                _check::<$prim, $prim>();
                _check::<&$prim, $prim>();
                _check::<&$prim, &$prim>();

                _check::<$wrap, $wrap>();
                _check::<&$wrap, $wrap>();
                _check::<&$wrap, &$wrap>();

                _check::<$prim, $wrap>();
                _check::<&$prim, $wrap>();
                _check::<&$prim, &$wrap>();
            };

            $(
                impl<T> $AddAssign<T> for $wrap where for<'a> $prim: $AddAssign<T> {
                    fn $add_assign(&mut self, rhs: T) {
                        self.get_mut().$add_assign(rhs);
                    }
                }

                impl $AddAssign<$wrap> for $prim {
                    fn $add_assign(&mut self, rhs: $wrap) {
                        self.$add_assign(rhs.get());
                    }
                }

                impl $AddAssign<&$wrap> for $prim {
                    fn $add_assign(&mut self, rhs: &$wrap) {
                        self.$add_assign(rhs.get());
                    }
                }

                const _: () = {
                    const fn _check<T, U>() where T: $AddAssign<U> {}
                    _check::<$prim, $prim>();
                    _check::<$prim, &$prim>();

                    _check::<$wrap, $prim>();
                    _check::<$wrap, &$prim>();
                    _check::<$wrap, $wrap>();
                    _check::<$wrap, &$wrap>();
                };
            )*
        )*
    };
}

macro_rules! impl_fmt {
    ($wrap:ty $(, $name:ident)*) => {
        $(
            impl fmt::$name for $wrap {
                fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                    self.get().fmt(f)
                }
            }
        )*
    };
}

macro_rules! impl_unary {
    ($prim:ty, $wrap:ty, $Not:ident :: $not:ident) => {
        impl $Not for $wrap {
            type Output = $prim;

            fn $not(self) -> Self::Output {
                self.into_inner().$not()
            }
        }

        impl $Not for &$wrap {
            type Output = $prim;

            fn $not(self) -> Self::Output {
                self.get().$not()
            }
        }
    };
}

macro_rules! impl_cmp {
    ($prim:ty, $wrap:ty) => {
        impl Eq for $wrap {}

        impl PartialEq<$wrap> for $prim {
            fn eq(&self, other: &$wrap) -> bool {
                *self == other.get()
            }

            fn ne(&self, other: &$wrap) -> bool {
                *self != other.get()
            }
        }

        impl<T> PartialEq<T> for $wrap where $prim: PartialEq<T> {
            fn eq(&self, other: &T) -> bool {
                self.get() == *other
            }

            fn ne(&self, other: &T) -> bool {
                self.get() != *other
            }
        }

        impl Ord for $wrap {
            fn cmp(&self, other: &Self) -> core::cmp::Ordering {
                self.get().cmp(&other.get())
            }
        }

        impl PartialOrd for $wrap {
            fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
                Some(self.cmp(other))
            }

            fn lt(&self, other: &Self) -> bool {
                self.get().lt(&other.get())
            }

            fn le(&self, other: &Self) -> bool {
                self.get().le(&other.get())
            }

            fn gt(&self, other: &Self) -> bool {
                self.get().gt(&other.get())
            }

            fn ge(&self, other: &Self) -> bool {
                self.get().ge(&other.get())
            }
        }

    };
}

macro_rules! define_atomic {
    (
        struct $wrap:ident($atomic:ty [$prim:ident, $ordering:ident])
        $(, not$NOT:tt)?
        $(, int$INT:tt)?
        $(, neg$NEG:tt)?
        $(, bit$BIT:tt)?
        // 嘿, 这简直是 C 预处理器!
    ) => {
        #[doc = concat!("Use [`Ordering::", stringify!($ordering), "`] ordering.")]
        #[repr(transparent)]
        #[derive(Default)]
        pub struct $wrap($atomic);

        const _: () = assert!(size_of::<$wrap>() == size_of::<$atomic>());

        impl Deref for $wrap {
            type Target = $atomic;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }
        impl DerefMut for $wrap {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }

        impl PrimaryAtomic for $wrap {
            type Primary = $prim;

            const LOAD_ORD: Ordering = ord_load(Self::COMPLEX_ORD);
            const STORE_ORD: Ordering = ord_store(Self::COMPLEX_ORD);
            const COMPLEX_ORD: Ordering = Ordering::$ordering;

            fn get(&self) -> $prim { self.get() }
        }

        impl $wrap {
            pub const fn new(v: $prim) -> Self {
                Self(<$atomic>::new(v))
            }

            pub fn try_from_raw<T>(value: T) -> Result<Self, <$prim as TryFrom<T>>::Error>
            where
                $prim: TryFrom<T>,
            {
                Ok(Self::new(value.try_into()?))
            }

            pub fn get(&self) -> $prim {
                self.0.load(Self::LOAD_ORD)
            }

            pub fn set(&self, val: $prim) {
                self.0.store(val, Self::STORE_ORD);
            }

            pub const fn into_inner(self) -> $prim {
                self.0.into_inner()
            }

            $(
                fn _use_int_flag() {let _ = stringify!($INT);}

                pub fn apply_add(&self, val: $prim) -> $prim {
                    self.0.fetch_add(val, Self::COMPLEX_ORD)
                }

                pub fn apply_sub(&self, val: $prim) -> $prim {
                    self.0.fetch_sub(val, Self::COMPLEX_ORD)
                }

                pub fn apply_max(&self, val: $prim) -> $prim {
                    self.0.fetch_max(val, Self::COMPLEX_ORD)
                }

                pub fn apply_min(&self, val: $prim) -> $prim {
                    self.0.fetch_min(val, Self::COMPLEX_ORD)
                }
            )?

            $(
                fn _use_bit_flag() {let _ = stringify!($BIT);}

                pub fn apply_and(&self, val: $prim) -> $prim {
                    self.0.fetch_and(val, Self::COMPLEX_ORD)
                }

                pub fn apply_nand(&self, val: $prim) -> $prim {
                    self.0.fetch_nand(val, Self::COMPLEX_ORD)
                }

                pub fn apply_or(&self, val: $prim) -> $prim {
                    self.0.fetch_or(val, Self::COMPLEX_ORD)
                }

                pub fn apply_xor(&self, val: $prim) -> $prim {
                    self.0.fetch_xor(val, Self::COMPLEX_ORD)
                }
            )?

            $(
                fn _use_not_flag() {let _ = stringify!($NOT);}

                pub fn apply_not(&self) -> $prim {
                    self.0.fetch_not(Self::COMPLEX_ORD)
                }
            )?
        }

        impl<T> From<T> for $wrap where $prim: From<T> {
            fn from(value: T) -> Self {
                Self(<$atomic>::from($prim::from(value)))
            }
        }

        impl Clone for $wrap {
            fn clone(&self) -> Self {
                self.get().into()
            }
        }

        impl FromStr for $wrap {
            type Err = <$prim as FromStr>::Err;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                s.parse().map(Self::new)
            }
        }

        impl Hash for $wrap {
            fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
                self.get().hash(state);
            }
        }

        impl_cmp!($prim, $wrap);
        impl_fmt!($wrap, Debug, Display);

        $(
            const _: () = {let _ = stringify!($INT);};

            impl_fmt!($wrap, Binary, LowerExp, LowerHex, Octal, UpperExp, UpperHex);

            impl Sum<$wrap> for $prim {
                fn sum<I: Iterator<Item = $wrap>>(iter: I) -> Self {
                    iter.map($wrap::into_inner).sum()
                }
            }

            impl Product<$wrap> for $prim {
                fn product<I: Iterator<Item = $wrap>>(iter: I) -> Self {
                    iter.map($wrap::into_inner).product()
                }
            }

            impl<T> Sum<T> for $wrap where $prim: Sum<T> {
                fn sum<I: Iterator<Item = T>>(iter: I) -> Self {
                    Self::new(iter.sum())
                }
            }

            impl<T> Product<T> for $wrap where $prim: Product<T> {
                fn product<I: Iterator<Item = T>>(iter: I) -> Self {
                    Self::new(iter.product())
                }
            }

            impl_binops!($prim, $wrap, {
                Add::add / AddAssign::add_assign;
                Sub::sub / SubAssign::sub_assign;
                Mul::mul / MulAssign::mul_assign;
                Div::div / DivAssign::div_assign;
                Rem::rem / RemAssign::rem_assign;
                Shl::shl / ShlAssign::shl_assign;
                Shr::shr / ShrAssign::shr_assign;
            });

            // 尽量不要加更多方法了, 这只是给常用方法提供一个更简单的路径
            impl $wrap {
                pub fn count_ones(&self) -> u32 { self.get().count_ones() }
                pub fn count_zeros(&self) -> u32 { self.get().count_zeros() }
                pub fn div_euclid(&self, rhs: $prim) -> $prim { self.get().div_euclid(rhs) }
                pub fn ilog(&self, rhs: $prim) -> u32 { self.get().ilog(rhs) }
                pub fn ilog2(&self) -> u32 { self.get().ilog2() }
                pub fn ilog10(&self) -> u32 { self.get().ilog10() }
                pub fn isqrt(&self) -> $prim { self.get().isqrt() }
                pub fn leading_ones(&self) -> u32 { self.get().leading_ones() }
                pub fn leading_zeros(&self) -> u32 { self.get().leading_zeros() }
                pub fn midpoint(&self, rhs: $prim) -> $prim { self.get().midpoint(rhs) }
                pub fn pow(&self, rhs: u32) -> $prim { self.get().pow(rhs) }
                pub fn rem_euclid(&self, rhs: $prim) -> $prim { self.get().rem_euclid(rhs) }
                pub fn reverse_bits(&self) -> $prim { self.get().reverse_bits() }
                pub fn rotate_left(&self, rhs: u32) -> $prim { self.get().rotate_left(rhs) }
                pub fn rotate_right(&self, rhs: u32) -> $prim { self.get().rotate_right(rhs) }
                pub fn trailing_ones(&self) -> u32 { self.get().trailing_ones() }
                pub fn trailing_zeros(&self) -> u32 { self.get().trailing_zeros() }
            }
        )?

        $(
            const _: () = {let _ = stringify!($NEG);};

            impl_unary!($prim, $wrap, Neg::neg);

            impl $wrap {
                pub fn is_negative(&self) -> bool { self.get().is_negative() }
                pub fn is_positive(&self) -> bool { self.get().is_positive() }
                pub fn abs(&self) -> $prim { self.get().abs() }
                pub fn signum(&self) -> $prim { self.get().signum() }
            }
        )?

        $(
            const _: () = {let _ = stringify!($BIT);};

            impl_unary!($prim, $wrap, Not::not);

            impl_binops!($prim, $wrap, {
                BitOr::bitor / BitOrAssign::bitor_assign;
                BitAnd::bitand / BitAndAssign::bitand_assign;
                BitXor::bitxor / BitXorAssign::bitxor_assign;
            });
        )?

        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        impl<'de> serde::Deserialize<'de> for $wrap {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>
            {
                let x = $prim::deserialize(deserializer)?;
                Ok($wrap::new(x))
            }
        }
        #[cfg(feature = "serde")]
        #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
        impl serde::Serialize for $wrap {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer
            {
                self.get().serialize(serializer)
            }
        }
        #[cfg(feature = "arbitrary")]
        #[cfg_attr(docsrs, doc(cfg(feature = "arbitrary")))]
        impl<'a> arbitrary::Arbitrary<'a> for $wrap {
            fn arbitrary(u: &mut arbitrary::Unstructured<'a>) -> Result<Self, arbitrary::Error> {
                let num = $prim::arbitrary(u)?;
                Ok(Self::new(num))
            }
        }
    };
}

const fn ord_load(ordering: Ordering) -> Ordering {
    match ordering {
        Ordering::Relaxed => Ordering::Relaxed,
        Ordering::Release => unreachable!(),
        Ordering::Acquire => unreachable!(),
        Ordering::AcqRel => Ordering::Acquire,
        Ordering::SeqCst => Ordering::SeqCst,
        _ => unreachable!(),
    }
}

const fn ord_store(ordering: Ordering) -> Ordering {
    match ordering {
        Ordering::Relaxed => Ordering::Relaxed,
        Ordering::Release => unreachable!(),
        Ordering::Acquire => unreachable!(),
        Ordering::AcqRel => Ordering::Release,
        Ordering::SeqCst => Ordering::SeqCst,
        _ => unreachable!(),
    }
}

pub trait PrimaryAtomic: Deref + DerefMut + fmt::Debug
    + Clone + Send + Sync + core::panic::UnwindSafe + core::panic::RefUnwindSafe
    + From<Self::Primary> + Unpin
    + Default + Eq + Ord + Hash + FromStr
{
    type Primary;

    const LOAD_ORD: Ordering;
    const STORE_ORD: Ordering;
    const COMPLEX_ORD: Ordering;

    fn get(&self) -> Self::Primary;
}

macro_rules! define_module {
    ($name:ident, $ordering:ident) => {
        #[doc = concat!("Use [`Ordering::", stringify!($ordering), "`] ordering.")]
        pub mod $name {
            use super::*;

            define_atomic!(struct AtomicBool(atomic::AtomicBool[bool, $ordering]),     not!, bit!);

            define_atomic!(struct AtomicU8(atomic::AtomicU8[u8, $ordering]),           int!, bit!);
            define_atomic!(struct AtomicU16(atomic::AtomicU16[u16, $ordering]),        int!, bit!);
            define_atomic!(struct AtomicU32(atomic::AtomicU32[u32, $ordering]),        int!, bit!);
            define_atomic!(struct AtomicU64(atomic::AtomicU64[u64, $ordering]),        int!, bit!);
            define_atomic!(struct AtomicUsize(atomic::AtomicUsize[usize, $ordering]),  int!, bit!);

            define_atomic!(struct AtomicI8(atomic::AtomicI8[i8, $ordering]),           int!, neg!, bit!);
            define_atomic!(struct AtomicI16(atomic::AtomicI16[i16, $ordering]),        int!, neg!, bit!);
            define_atomic!(struct AtomicI32(atomic::AtomicI32[i32, $ordering]),        int!, neg!, bit!);
            define_atomic!(struct AtomicI64(atomic::AtomicI64[i64, $ordering]),        int!, neg!, bit!);
            define_atomic!(struct AtomicIsize(atomic::AtomicIsize[isize, $ordering]),  int!, neg!, bit!);
        }
    };
}

define_module!(relaxed, Relaxed);
define_module!(acqrel, AcqRel);
define_module!(seqcst, SeqCst);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let mut num = relaxed::AtomicU32::new(2);
        assert_eq!(num, 2);
        assert_eq!(2, num);
        assert_eq!(num, num);

        num += 1;
        assert_eq!(num, 3);
        assert_eq!(3, num);
        assert_eq!(num, num);

        num.fetch_add(3, Ordering::Relaxed);
        assert_eq!(num, 6);
        assert_eq!(6, num);
        assert_eq!(num, num);

        num.apply_add(2);
        assert_eq!(num, 8);
        assert_eq!(8, num);
        assert_eq!(num, num);

        num.set(9);
        assert_eq!(num, 9);
        assert_eq!(9, num);
        assert_eq!(num, num);

        let _ = format_args!("{num}");
        let _ = format_args!("{num:?}");
        let _ = format_args!("{num:x}");

        let _ = relaxed::AtomicU32::from(2u8); // mixed 'From'
        let _ = relaxed::AtomicU32::try_from_raw(2i128); // mixed wrapped try-from
    }

    #[test]
    fn methods() {
        let _f = relaxed::AtomicBool::apply_not;
        let _f = relaxed::AtomicBool::apply_and;
        let _f = relaxed::AtomicI8::neg;
        let _f = relaxed::AtomicI8::not;
        let _f = relaxed::AtomicU8::not;
        let _f = relaxed::AtomicU8::apply_and;
        let _f = relaxed::AtomicU8::ilog;
        let _f = relaxed::AtomicI8::ilog;
        let _f = relaxed::AtomicI8::abs;
    }
}
