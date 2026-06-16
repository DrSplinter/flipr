use std::marker::PhantomData;

pub mod cpu;
pub use cpu::*;

pub mod num;
pub use num::*;

pub trait Function {
    type Input;
    type Output;

    fn then<F>(self, next: F) -> Then<Self, F>
    where
        Self: Sized,
        F: Function<Input = Self::Output>,
    {
        Then { first: self, next }
    }
}

pub trait FunctionTuple: Sized {
    fn tuple(self) -> tuple::Tuple<Self> {
        tuple::Tuple::new(self)
    }

    fn switch(self) -> switch::Switch<Self> {
        switch::Switch::new(self)
    }
}

macro_rules! impl_function_tuple_for {
    ($($function:ident),+) => {
        impl<$($function),+> FunctionTuple for ($($function,)+)
        where
            $($function: Function,)+
        {
        }
    };
}

impl_function_tuple_for!(F0);
impl_function_tuple_for!(F0, F1);
impl_function_tuple_for!(F0, F1, F2);
impl_function_tuple_for!(F0, F1, F2, F3);
impl_function_tuple_for!(F0, F1, F2, F3, F4);
impl_function_tuple_for!(F0, F1, F2, F3, F4, F5);
impl_function_tuple_for!(F0, F1, F2, F3, F4, F5, F6);
impl_function_tuple_for!(F0, F1, F2, F3, F4, F5, F6, F7);

pub mod switch;
pub use switch::*;

pub mod tuple;
pub use tuple::*;

pub struct Identity<T>(PhantomData<T>);

pub fn id<T>() -> Identity<T> {
    Identity(PhantomData)
}

impl<T> Function for Identity<T> {
    type Input = T;
    type Output = T;
}

pub struct Then<F1, F2> {
    first: F1,
    next: F2,
}

impl<F1, F2> Function for Then<F1, F2>
where
    F1: Function,
    F2: Function<Input = F1::Output>,
{
    type Input = F1::Input;
    type Output = F2::Output;
}

pub struct Constant<A, B> {
    value: B,
    _phantom: PhantomData<A>,
}

pub fn constant<A, B>(value: B) -> Constant<A, B> {
    Constant {
        value,
        _phantom: PhantomData,
    }
}

impl<A, B> Function for Constant<A, B>
where
    B: Clone,
{
    type Input = A;
    type Output = B;
}
