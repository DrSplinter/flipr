use std::marker::PhantomData;

use crate::function::{Function, FunctionTuple};

pub struct Tuple<Functions> {
    pub(super) functions: Functions,
}

impl<Functions> Tuple<Functions> {
    pub(super) fn new(functions: Functions) -> Self {
        Self { functions }
    }
}

pub fn tuple<Functions>(functions: Functions) -> Tuple<Functions>
where
    Functions: FunctionTuple,
{
    Tuple::new(functions)
}

macro_rules! impl_tuple_function {
    ($first:ident) => {
        impl<$first> Function for Tuple<($first,)>
        where
            $first: Function,
        {
            type Input = <$first as Function>::Input;
            type Output = (<$first as Function>::Output,);
        }
    };
    ($first:ident, $($rest:ident),+) => {
        impl<$first, $($rest),+> Function for Tuple<($first, $($rest,)+)>
        where
            $first: Function,
            $($rest: Function<Input = <$first as Function>::Input>,)+
        {
            type Input = <$first as Function>::Input;
            type Output = (
                <$first as Function>::Output,
                $(<$rest as Function>::Output,)+
            );
        }
    };
}

impl_tuple_function!(F0);
impl_tuple_function!(F0, F1);
impl_tuple_function!(F0, F1, F2);
impl_tuple_function!(F0, F1, F2, F3);
impl_tuple_function!(F0, F1, F2, F3, F4);
impl_tuple_function!(F0, F1, F2, F3, F4, F5);
impl_tuple_function!(F0, F1, F2, F3, F4, F5, F6);
impl_tuple_function!(F0, F1, F2, F3, F4, F5, F6, F7);

pub trait TupleElement<const INDEX: usize> {
    type Element;

    fn into_element(self) -> Self::Element;
}

macro_rules! impl_tuple_element {
    ($index:literal, $element:ident, ($($types:ident),+), ($($patterns:pat),+), $value:ident) => {
        impl<$($types),+> TupleElement<$index> for ($($types,)+) {
            type Element = $element;

            fn into_element(self) -> Self::Element {
                let ($($patterns,)+) = self;
                $value
            }
        }
    };
}

impl_tuple_element!(0, A0, (A0), (value), value);
impl_tuple_element!(0, A0, (A0, A1), (value, _), value);
impl_tuple_element!(1, A1, (A0, A1), (_, value), value);
impl_tuple_element!(0, A0, (A0, A1, A2), (value, _, _), value);
impl_tuple_element!(1, A1, (A0, A1, A2), (_, value, _), value);
impl_tuple_element!(2, A2, (A0, A1, A2), (_, _, value), value);
impl_tuple_element!(0, A0, (A0, A1, A2, A3), (value, _, _, _), value);
impl_tuple_element!(1, A1, (A0, A1, A2, A3), (_, value, _, _), value);
impl_tuple_element!(2, A2, (A0, A1, A2, A3), (_, _, value, _), value);
impl_tuple_element!(3, A3, (A0, A1, A2, A3), (_, _, _, value), value);
impl_tuple_element!(0, A0, (A0, A1, A2, A3, A4), (value, _, _, _, _), value);
impl_tuple_element!(1, A1, (A0, A1, A2, A3, A4), (_, value, _, _, _), value);
impl_tuple_element!(2, A2, (A0, A1, A2, A3, A4), (_, _, value, _, _), value);
impl_tuple_element!(3, A3, (A0, A1, A2, A3, A4), (_, _, _, value, _), value);
impl_tuple_element!(4, A4, (A0, A1, A2, A3, A4), (_, _, _, _, value), value);
impl_tuple_element!(
    0,
    A0,
    (A0, A1, A2, A3, A4, A5),
    (value, _, _, _, _, _),
    value
);
impl_tuple_element!(
    1,
    A1,
    (A0, A1, A2, A3, A4, A5),
    (_, value, _, _, _, _),
    value
);
impl_tuple_element!(
    2,
    A2,
    (A0, A1, A2, A3, A4, A5),
    (_, _, value, _, _, _),
    value
);
impl_tuple_element!(
    3,
    A3,
    (A0, A1, A2, A3, A4, A5),
    (_, _, _, value, _, _),
    value
);
impl_tuple_element!(
    4,
    A4,
    (A0, A1, A2, A3, A4, A5),
    (_, _, _, _, value, _),
    value
);
impl_tuple_element!(
    5,
    A5,
    (A0, A1, A2, A3, A4, A5),
    (_, _, _, _, _, value),
    value
);
impl_tuple_element!(
    0,
    A0,
    (A0, A1, A2, A3, A4, A5, A6),
    (value, _, _, _, _, _, _),
    value
);
impl_tuple_element!(
    1,
    A1,
    (A0, A1, A2, A3, A4, A5, A6),
    (_, value, _, _, _, _, _),
    value
);
impl_tuple_element!(
    2,
    A2,
    (A0, A1, A2, A3, A4, A5, A6),
    (_, _, value, _, _, _, _),
    value
);
impl_tuple_element!(
    3,
    A3,
    (A0, A1, A2, A3, A4, A5, A6),
    (_, _, _, value, _, _, _),
    value
);
impl_tuple_element!(
    4,
    A4,
    (A0, A1, A2, A3, A4, A5, A6),
    (_, _, _, _, value, _, _),
    value
);
impl_tuple_element!(
    5,
    A5,
    (A0, A1, A2, A3, A4, A5, A6),
    (_, _, _, _, _, value, _),
    value
);
impl_tuple_element!(
    6,
    A6,
    (A0, A1, A2, A3, A4, A5, A6),
    (_, _, _, _, _, _, value),
    value
);
impl_tuple_element!(
    0,
    A0,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (value, _, _, _, _, _, _, _),
    value
);
impl_tuple_element!(
    1,
    A1,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (_, value, _, _, _, _, _, _),
    value
);
impl_tuple_element!(
    2,
    A2,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (_, _, value, _, _, _, _, _),
    value
);
impl_tuple_element!(
    3,
    A3,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (_, _, _, value, _, _, _, _),
    value
);
impl_tuple_element!(
    4,
    A4,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (_, _, _, _, value, _, _, _),
    value
);
impl_tuple_element!(
    5,
    A5,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (_, _, _, _, _, value, _, _),
    value
);
impl_tuple_element!(
    6,
    A6,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (_, _, _, _, _, _, value, _),
    value
);
impl_tuple_element!(
    7,
    A7,
    (A0, A1, A2, A3, A4, A5, A6, A7),
    (_, _, _, _, _, _, _, value),
    value
);

macro_rules! define_selector {
    ($name:ident, $constructor:ident, $index:literal) => {
        pub struct $name<Input>(PhantomData<Input>);

        pub fn $constructor<Input>() -> $name<Input> {
            $name(PhantomData)
        }

        impl<Input> Function for $name<Input>
        where
            Input: TupleElement<$index>,
        {
            type Input = Input;
            type Output = <Input as TupleElement<$index>>::Element;
        }
    };
}

define_selector!(N0, n0, 0);
define_selector!(N1, n1, 1);
define_selector!(N2, n2, 2);
define_selector!(N3, n3, 3);
define_selector!(N4, n4, 4);
define_selector!(N5, n5, 5);
define_selector!(N6, n6, 6);
define_selector!(N7, n7, 7);
