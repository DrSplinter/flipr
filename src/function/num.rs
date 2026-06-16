use std::marker::PhantomData;

use crate::function::Function;

pub struct Add<A, B, C>(PhantomData<(A, B, C)>);

pub fn add<A, B, C>() -> Add<A, B, C> {
    Add(PhantomData)
}

impl<A, B, C> Function for Add<A, B, C>
where
    A: std::ops::Add<B, Output = C>,
{
    type Input = (A, B);
    type Output = C;
}
