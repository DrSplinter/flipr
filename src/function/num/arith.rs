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

pub struct Sub<A, B, C>(PhantomData<(A, B, C)>);

pub fn sub<A, B, C>() -> Sub<A, B, C> {
    Sub(PhantomData)
}

impl<A, B, C> Function for Sub<A, B, C>
where
    A: std::ops::Sub<B, Output = C>,
{
    type Input = (A, B);
    type Output = C;
}

pub struct Mul<A, B, C>(PhantomData<(A, B, C)>);

pub fn mul<A, B, C>() -> Mul<A, B, C> {
    Mul(PhantomData)
}

impl<A, B, C> Function for Mul<A, B, C>
where
    A: std::ops::Mul<B, Output = C>,
{
    type Input = (A, B);
    type Output = C;
}

pub struct Div<A, B, C>(PhantomData<(A, B, C)>);

pub fn div<A, B, C>() -> Div<A, B, C> {
    Div(PhantomData)
}

impl<A, B, C> Function for Div<A, B, C>
where
    A: std::ops::Div<B, Output = C>,
{
    type Input = (A, B);
    type Output = C;
}

pub struct Neg<A, B>(PhantomData<(A, B)>);

pub fn neg<A, B>() -> Neg<A, B> {
    Neg(PhantomData)
}

impl<A, B> Function for Neg<A, B>
where
    A: std::ops::Neg<Output = B>,
{
    type Input = A;
    type Output = B;
}
