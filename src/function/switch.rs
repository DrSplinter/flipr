use std::marker::PhantomData;

use crate::function::{Function, FunctionTuple};

pub struct Switch<Functions> {
    pub(super) functions: Functions,
}

impl<Functions> Switch<Functions> {
    pub(super) fn new(functions: Functions) -> Self {
        Self { functions }
    }
}

pub fn switch<Functions>(functions: Functions) -> Switch<Functions>
where
    Functions: FunctionTuple,
{
    Switch::new(functions)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Alt0 {}

macro_rules! define_switch {
    ($name:ident, ($($type:ident),+), $(($variant:ident, $input:ident)),+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name<$($type),+> {
            $($variant($input),)+
        }
    };
}

define_switch!(Alt1, (T0), (C0, T0));
define_switch!(Alt2, (T0, T1), (C0, T0), (C1, T1));
define_switch!(Alt3, (T0, T1, T2), (C0, T0), (C1, T1), (C2, T2));
define_switch!(
    Alt4,
    (T0, T1, T2, T3),
    (C0, T0),
    (C1, T1),
    (C2, T2),
    (C3, T3)
);
define_switch!(
    Alt5,
    (T0, T1, T2, T3, T4),
    (C0, T0),
    (C1, T1),
    (C2, T2),
    (C3, T3),
    (C4, T4)
);
define_switch!(
    Alt6,
    (T0, T1, T2, T3, T4, T5),
    (C0, T0),
    (C1, T1),
    (C2, T2),
    (C3, T3),
    (C4, T4),
    (C5, T5)
);
define_switch!(
    Alt7,
    (T0, T1, T2, T3, T4, T5, T6),
    (C0, T0),
    (C1, T1),
    (C2, T2),
    (C3, T3),
    (C4, T4),
    (C5, T5),
    (C6, T6)
);
define_switch!(
    Alt8,
    (T0, T1, T2, T3, T4, T5, T6, T7),
    (C0, T0),
    (C1, T1),
    (C2, T2),
    (C3, T3),
    (C4, T4),
    (C5, T5),
    (C6, T6),
    (C7, T7)
);

macro_rules! impl_switch_function {
    ($switch:ident, $first:ident) => {
        impl<$first> Function for Switch<($first,)>
        where
            $first: Function,
        {
            type Input = $switch<<$first as Function>::Input>;
            type Output = <$first as Function>::Output;
        }
    };
    ($switch:ident, $first:ident, $($rest:ident),+) => {
        impl<$first, $($rest),+> Function for Switch<($first, $($rest,)+)>
        where
            $first: Function,
            $($rest: Function<Output = <$first as Function>::Output>,)+
        {
            type Input = $switch<
                <$first as Function>::Input,
                $(<$rest as Function>::Input,)+
            >;
            type Output = <$first as Function>::Output;
        }
    };
}

impl_switch_function!(Alt1, F0);
impl_switch_function!(Alt2, F0, F1);
impl_switch_function!(Alt3, F0, F1, F2);
impl_switch_function!(Alt4, F0, F1, F2, F3);
impl_switch_function!(Alt5, F0, F1, F2, F3, F4);
impl_switch_function!(Alt6, F0, F1, F2, F3, F4, F5);
impl_switch_function!(Alt7, F0, F1, F2, F3, F4, F5, F6);
impl_switch_function!(Alt8, F0, F1, F2, F3, F4, F5, F6, F7);

macro_rules! define_switch_constructor {
    ($name:ident, $switch:ident, $input:ident, ($($types:ident),+)) => {
        pub struct $name<$($types),+>(PhantomData<($($types,)+)>);

        impl<$($types),+> $name<$($types),+> {
            pub fn new() -> Self {
                Self(PhantomData)
            }
        }

        impl<$($types),+> Default for $name<$($types),+> {
            fn default() -> Self {
                Self::new()
            }
        }

        impl<$($types),+> Function for $name<$($types),+> {
            type Input = $input;
            type Output = $switch<$($types),+>;
        }
    };
}

define_switch_constructor!(Alt1C0, Alt1, T0, (T0));
define_switch_constructor!(Alt2C0, Alt2, T0, (T0, T1));
define_switch_constructor!(Alt2C1, Alt2, T1, (T0, T1));
define_switch_constructor!(Alt3C0, Alt3, T0, (T0, T1, T2));
define_switch_constructor!(Alt3C1, Alt3, T1, (T0, T1, T2));
define_switch_constructor!(Alt3C2, Alt3, T2, (T0, T1, T2));
define_switch_constructor!(Alt4C0, Alt4, T0, (T0, T1, T2, T3));
define_switch_constructor!(Alt4C1, Alt4, T1, (T0, T1, T2, T3));
define_switch_constructor!(Alt4C2, Alt4, T2, (T0, T1, T2, T3));
define_switch_constructor!(Alt4C3, Alt4, T3, (T0, T1, T2, T3));
define_switch_constructor!(Alt5C0, Alt5, T0, (T0, T1, T2, T3, T4));
define_switch_constructor!(Alt5C1, Alt5, T1, (T0, T1, T2, T3, T4));
define_switch_constructor!(Alt5C2, Alt5, T2, (T0, T1, T2, T3, T4));
define_switch_constructor!(Alt5C3, Alt5, T3, (T0, T1, T2, T3, T4));
define_switch_constructor!(Alt5C4, Alt5, T4, (T0, T1, T2, T3, T4));
define_switch_constructor!(Alt6C0, Alt6, T0, (T0, T1, T2, T3, T4, T5));
define_switch_constructor!(Alt6C1, Alt6, T1, (T0, T1, T2, T3, T4, T5));
define_switch_constructor!(Alt6C2, Alt6, T2, (T0, T1, T2, T3, T4, T5));
define_switch_constructor!(Alt6C3, Alt6, T3, (T0, T1, T2, T3, T4, T5));
define_switch_constructor!(Alt6C4, Alt6, T4, (T0, T1, T2, T3, T4, T5));
define_switch_constructor!(Alt6C5, Alt6, T5, (T0, T1, T2, T3, T4, T5));
define_switch_constructor!(Alt7C0, Alt7, T0, (T0, T1, T2, T3, T4, T5, T6));
define_switch_constructor!(Alt7C1, Alt7, T1, (T0, T1, T2, T3, T4, T5, T6));
define_switch_constructor!(Alt7C2, Alt7, T2, (T0, T1, T2, T3, T4, T5, T6));
define_switch_constructor!(Alt7C3, Alt7, T3, (T0, T1, T2, T3, T4, T5, T6));
define_switch_constructor!(Alt7C4, Alt7, T4, (T0, T1, T2, T3, T4, T5, T6));
define_switch_constructor!(Alt7C5, Alt7, T5, (T0, T1, T2, T3, T4, T5, T6));
define_switch_constructor!(Alt7C6, Alt7, T6, (T0, T1, T2, T3, T4, T5, T6));
define_switch_constructor!(Alt8C0, Alt8, T0, (T0, T1, T2, T3, T4, T5, T6, T7));
define_switch_constructor!(Alt8C1, Alt8, T1, (T0, T1, T2, T3, T4, T5, T6, T7));
define_switch_constructor!(Alt8C2, Alt8, T2, (T0, T1, T2, T3, T4, T5, T6, T7));
define_switch_constructor!(Alt8C3, Alt8, T3, (T0, T1, T2, T3, T4, T5, T6, T7));
define_switch_constructor!(Alt8C4, Alt8, T4, (T0, T1, T2, T3, T4, T5, T6, T7));
define_switch_constructor!(Alt8C5, Alt8, T5, (T0, T1, T2, T3, T4, T5, T6, T7));
define_switch_constructor!(Alt8C6, Alt8, T6, (T0, T1, T2, T3, T4, T5, T6, T7));
define_switch_constructor!(Alt8C7, Alt8, T7, (T0, T1, T2, T3, T4, T5, T6, T7));

macro_rules! define_alt_constructor_fn {
    ($constructor:ident, $function:ident, ($($types:ident),+)) => {
        pub fn $constructor<$($types),+>() -> $function<$($types),+> {
            $function::new()
        }
    };
}

define_alt_constructor_fn!(alt1_0, Alt1C0, (T0));
define_alt_constructor_fn!(alt2_0, Alt2C0, (T0, T1));
define_alt_constructor_fn!(alt2_1, Alt2C1, (T0, T1));
define_alt_constructor_fn!(alt3_0, Alt3C0, (T0, T1, T2));
define_alt_constructor_fn!(alt3_1, Alt3C1, (T0, T1, T2));
define_alt_constructor_fn!(alt3_2, Alt3C2, (T0, T1, T2));
define_alt_constructor_fn!(alt4_0, Alt4C0, (T0, T1, T2, T3));
define_alt_constructor_fn!(alt4_1, Alt4C1, (T0, T1, T2, T3));
define_alt_constructor_fn!(alt4_2, Alt4C2, (T0, T1, T2, T3));
define_alt_constructor_fn!(alt4_3, Alt4C3, (T0, T1, T2, T3));
define_alt_constructor_fn!(alt5_0, Alt5C0, (T0, T1, T2, T3, T4));
define_alt_constructor_fn!(alt5_1, Alt5C1, (T0, T1, T2, T3, T4));
define_alt_constructor_fn!(alt5_2, Alt5C2, (T0, T1, T2, T3, T4));
define_alt_constructor_fn!(alt5_3, Alt5C3, (T0, T1, T2, T3, T4));
define_alt_constructor_fn!(alt5_4, Alt5C4, (T0, T1, T2, T3, T4));
define_alt_constructor_fn!(alt6_0, Alt6C0, (T0, T1, T2, T3, T4, T5));
define_alt_constructor_fn!(alt6_1, Alt6C1, (T0, T1, T2, T3, T4, T5));
define_alt_constructor_fn!(alt6_2, Alt6C2, (T0, T1, T2, T3, T4, T5));
define_alt_constructor_fn!(alt6_3, Alt6C3, (T0, T1, T2, T3, T4, T5));
define_alt_constructor_fn!(alt6_4, Alt6C4, (T0, T1, T2, T3, T4, T5));
define_alt_constructor_fn!(alt6_5, Alt6C5, (T0, T1, T2, T3, T4, T5));
define_alt_constructor_fn!(alt7_0, Alt7C0, (T0, T1, T2, T3, T4, T5, T6));
define_alt_constructor_fn!(alt7_1, Alt7C1, (T0, T1, T2, T3, T4, T5, T6));
define_alt_constructor_fn!(alt7_2, Alt7C2, (T0, T1, T2, T3, T4, T5, T6));
define_alt_constructor_fn!(alt7_3, Alt7C3, (T0, T1, T2, T3, T4, T5, T6));
define_alt_constructor_fn!(alt7_4, Alt7C4, (T0, T1, T2, T3, T4, T5, T6));
define_alt_constructor_fn!(alt7_5, Alt7C5, (T0, T1, T2, T3, T4, T5, T6));
define_alt_constructor_fn!(alt7_6, Alt7C6, (T0, T1, T2, T3, T4, T5, T6));
define_alt_constructor_fn!(alt8_0, Alt8C0, (T0, T1, T2, T3, T4, T5, T6, T7));
define_alt_constructor_fn!(alt8_1, Alt8C1, (T0, T1, T2, T3, T4, T5, T6, T7));
define_alt_constructor_fn!(alt8_2, Alt8C2, (T0, T1, T2, T3, T4, T5, T6, T7));
define_alt_constructor_fn!(alt8_3, Alt8C3, (T0, T1, T2, T3, T4, T5, T6, T7));
define_alt_constructor_fn!(alt8_4, Alt8C4, (T0, T1, T2, T3, T4, T5, T6, T7));
define_alt_constructor_fn!(alt8_5, Alt8C5, (T0, T1, T2, T3, T4, T5, T6, T7));
define_alt_constructor_fn!(alt8_6, Alt8C6, (T0, T1, T2, T3, T4, T5, T6, T7));
define_alt_constructor_fn!(alt8_7, Alt8C7, (T0, T1, T2, T3, T4, T5, T6, T7));
