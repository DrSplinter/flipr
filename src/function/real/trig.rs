use std::marker::PhantomData;

use crate::function::Function;

pub struct Sin<T>(PhantomData<T>);

pub fn sin<T>() -> Sin<T> {
    Sin(PhantomData)
}

pub struct Cos<T>(PhantomData<T>);

pub fn cos<T>() -> Cos<T> {
    Cos(PhantomData)
}

macro_rules! impl_trig_function {
    ($function:ident, $type:ty) => {
        impl Function for $function<$type> {
            type Input = $type;
            type Output = $type;
        }
    };
}

impl_trig_function!(Sin, f32);
impl_trig_function!(Sin, f64);
impl_trig_function!(Cos, f32);
impl_trig_function!(Cos, f64);
