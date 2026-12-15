// Implements the op and assign variant for a type
#[rustfmt::skip]
macro_rules! impl_op {
    ($t:ty, $trait:ident::$fn:ident | $assign:ident::$assign_fn:ident) => {
        impl std::ops::$trait for $t {
            type Output = Self;
            #[inline(always)]
            fn $fn(self, rhs: Self) -> Self { Self(std::ops::$trait::$fn(self.0, rhs.0)) }
        }
        impl std::ops::$assign for $t {
            #[inline(always)]
            fn $assign_fn(&mut self, rhs: Self) { std::ops::$assign::$assign_fn(&mut self.0, rhs.0) }
        }
    };

    ($t:ty, $inner:ty, $trait:ident::$fn:ident | $assign:ident::$assign_fn:ident) => {
        impl_op!($t, $trait::$fn | $assign::$assign_fn);

        impl std::ops::$trait<$inner> for $t {
            type Output = Self;
            #[inline(always)]
            fn $fn(self, rhs: $inner) -> Self { Self(std::ops::$trait::$fn(self.0, rhs)) }
        }
        impl std::ops::$assign<$inner> for $t {
            #[inline(always)]
            fn $assign_fn(&mut self, rhs: $inner) { std::ops::$assign::$assign_fn(&mut self.0, rhs) }
        }
    };
}

pub(crate) use impl_op;
