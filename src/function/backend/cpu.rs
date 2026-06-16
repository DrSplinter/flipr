use crate::function::{Function, Identity, Switch, Then, Tuple, TupleElement};

pub trait CpuFunction: Function {
    fn apply(&self, input: Self::Input) -> Self::Output;

    fn compile(self) -> Box<dyn Fn(Self::Input) -> Self::Output>
    where
        Self: Sized + 'static,
    {
        Box::new(move |input: Self::Input| self.apply(input))
    }
}

impl<T> CpuFunction for Identity<T> {
    fn apply(&self, input: Self::Input) -> Self::Output {
        input
    }
}

impl<F1, F2> CpuFunction for Then<F1, F2>
where
    F1: CpuFunction,
    F2: CpuFunction<Input = F1::Output>,
{
    fn apply(&self, input: Self::Input) -> Self::Output {
        let intermediate = self.first.apply(input);
        self.next.apply(intermediate)
    }
}

macro_rules! impl_cpu_tuple {
    ($first_type:ident: $first_value:ident) => {
        impl<$first_type> CpuFunction for Tuple<($first_type,)>
        where
            $first_type: CpuFunction,
        {
            fn apply(&self, input: Self::Input) -> Self::Output {
                let ($first_value,) = &self.functions;
                ($first_value.apply(input),)
            }
        }
    };
    ($first_type:ident: $first_value:ident, $($rest_type:ident: $rest_value:ident),+) => {
        impl<$first_type, $($rest_type),+> CpuFunction for Tuple<($first_type, $($rest_type,)+)>
        where
            $first_type: CpuFunction,
            $($rest_type: CpuFunction<Input = <$first_type as Function>::Input>,)+
            <$first_type as Function>::Input: Clone,
        {
            fn apply(&self, input: Self::Input) -> Self::Output {
                let ($first_value, $($rest_value,)+) = &self.functions;
                (
                    $first_value.apply(input.clone()),
                    $($rest_value.apply(input.clone()),)+
                )
            }
        }
    };
}

impl_cpu_tuple!(F0: f0);
impl_cpu_tuple!(F0: f0, F1: f1);
impl_cpu_tuple!(F0: f0, F1: f1, F2: f2);
impl_cpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3);
impl_cpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4);
impl_cpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4, F5: f5);
impl_cpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4, F5: f5, F6: f6);
impl_cpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4, F5: f5, F6: f6, F7: f7);

macro_rules! impl_cpu_switch {
    ($switch:ident, $first_type:ident: $first_value:ident => $first_variant:ident) => {
        impl<$first_type> CpuFunction for Switch<($first_type,)>
        where
            $first_type: CpuFunction,
        {
            fn apply(&self, input: Self::Input) -> Self::Output {
                let ($first_value,) = &self.functions;
                match input {
                    crate::function::$switch::$first_variant(value) => $first_value.apply(value),
                }
            }
        }
    };
    ($switch:ident, $first_type:ident: $first_value:ident => $first_variant:ident, $($rest_type:ident: $rest_value:ident => $rest_variant:ident),+) => {
        impl<$first_type, $($rest_type),+> CpuFunction for Switch<($first_type, $($rest_type,)+)>
        where
            $first_type: CpuFunction,
            $($rest_type: CpuFunction<Output = <$first_type as Function>::Output>,)+
        {
            fn apply(&self, input: Self::Input) -> Self::Output {
                let ($first_value, $($rest_value,)+) = &self.functions;
                match input {
                    crate::function::$switch::$first_variant(value) => $first_value.apply(value),
                    $(crate::function::$switch::$rest_variant(value) => $rest_value.apply(value),)+
                }
            }
        }
    };
}

impl_cpu_switch!(Alt1, F0: f0 => C0);
impl_cpu_switch!(Alt2, F0: f0 => C0, F1: f1 => C1);
impl_cpu_switch!(Alt3, F0: f0 => C0, F1: f1 => C1, F2: f2 => C2);
impl_cpu_switch!(Alt4, F0: f0 => C0, F1: f1 => C1, F2: f2 => C2, F3: f3 => C3);
impl_cpu_switch!(Alt5, F0: f0 => C0, F1: f1 => C1, F2: f2 => C2, F3: f3 => C3, F4: f4 => C4);
impl_cpu_switch!(Alt6, F0: f0 => C0, F1: f1 => C1, F2: f2 => C2, F3: f3 => C3, F4: f4 => C4, F5: f5 => C5);
impl_cpu_switch!(Alt7, F0: f0 => C0, F1: f1 => C1, F2: f2 => C2, F3: f3 => C3, F4: f4 => C4, F5: f5 => C5, F6: f6 => C6);
impl_cpu_switch!(Alt8, F0: f0 => C0, F1: f1 => C1, F2: f2 => C2, F3: f3 => C3, F4: f4 => C4, F5: f5 => C5, F6: f6 => C6, F7: f7 => C7);

macro_rules! impl_cpu_selector {
    ($name:ident, $index:literal) => {
        impl<Input> CpuFunction for crate::function::$name<Input>
        where
            Input: TupleElement<$index>,
        {
            fn apply(&self, input: Self::Input) -> Self::Output {
                input.into_element()
            }
        }
    };
}

impl_cpu_selector!(N0, 0);
impl_cpu_selector!(N1, 1);
impl_cpu_selector!(N2, 2);
impl_cpu_selector!(N3, 3);
impl_cpu_selector!(N4, 4);
impl_cpu_selector!(N5, 5);
impl_cpu_selector!(N6, 6);
impl_cpu_selector!(N7, 7);

macro_rules! impl_cpu_switch_constructor {
    ($name:ident, $switch:ident, $variant:ident, ($($types:ident),+)) => {
        impl<$($types),+> CpuFunction for crate::function::$name<$($types),+> {
            fn apply(&self, input: Self::Input) -> Self::Output {
                crate::function::$switch::$variant(input)
            }
        }
    };
}

impl_cpu_switch_constructor!(Alt1C0, Alt1, C0, (T0));
impl_cpu_switch_constructor!(Alt2C0, Alt2, C0, (T0, T1));
impl_cpu_switch_constructor!(Alt2C1, Alt2, C1, (T0, T1));
impl_cpu_switch_constructor!(Alt3C0, Alt3, C0, (T0, T1, T2));
impl_cpu_switch_constructor!(Alt3C1, Alt3, C1, (T0, T1, T2));
impl_cpu_switch_constructor!(Alt3C2, Alt3, C2, (T0, T1, T2));
impl_cpu_switch_constructor!(Alt4C0, Alt4, C0, (T0, T1, T2, T3));
impl_cpu_switch_constructor!(Alt4C1, Alt4, C1, (T0, T1, T2, T3));
impl_cpu_switch_constructor!(Alt4C2, Alt4, C2, (T0, T1, T2, T3));
impl_cpu_switch_constructor!(Alt4C3, Alt4, C3, (T0, T1, T2, T3));
impl_cpu_switch_constructor!(Alt5C0, Alt5, C0, (T0, T1, T2, T3, T4));
impl_cpu_switch_constructor!(Alt5C1, Alt5, C1, (T0, T1, T2, T3, T4));
impl_cpu_switch_constructor!(Alt5C2, Alt5, C2, (T0, T1, T2, T3, T4));
impl_cpu_switch_constructor!(Alt5C3, Alt5, C3, (T0, T1, T2, T3, T4));
impl_cpu_switch_constructor!(Alt5C4, Alt5, C4, (T0, T1, T2, T3, T4));
impl_cpu_switch_constructor!(Alt6C0, Alt6, C0, (T0, T1, T2, T3, T4, T5));
impl_cpu_switch_constructor!(Alt6C1, Alt6, C1, (T0, T1, T2, T3, T4, T5));
impl_cpu_switch_constructor!(Alt6C2, Alt6, C2, (T0, T1, T2, T3, T4, T5));
impl_cpu_switch_constructor!(Alt6C3, Alt6, C3, (T0, T1, T2, T3, T4, T5));
impl_cpu_switch_constructor!(Alt6C4, Alt6, C4, (T0, T1, T2, T3, T4, T5));
impl_cpu_switch_constructor!(Alt6C5, Alt6, C5, (T0, T1, T2, T3, T4, T5));
impl_cpu_switch_constructor!(Alt7C0, Alt7, C0, (T0, T1, T2, T3, T4, T5, T6));
impl_cpu_switch_constructor!(Alt7C1, Alt7, C1, (T0, T1, T2, T3, T4, T5, T6));
impl_cpu_switch_constructor!(Alt7C2, Alt7, C2, (T0, T1, T2, T3, T4, T5, T6));
impl_cpu_switch_constructor!(Alt7C3, Alt7, C3, (T0, T1, T2, T3, T4, T5, T6));
impl_cpu_switch_constructor!(Alt7C4, Alt7, C4, (T0, T1, T2, T3, T4, T5, T6));
impl_cpu_switch_constructor!(Alt7C5, Alt7, C5, (T0, T1, T2, T3, T4, T5, T6));
impl_cpu_switch_constructor!(Alt7C6, Alt7, C6, (T0, T1, T2, T3, T4, T5, T6));
impl_cpu_switch_constructor!(Alt8C0, Alt8, C0, (T0, T1, T2, T3, T4, T5, T6, T7));
impl_cpu_switch_constructor!(Alt8C1, Alt8, C1, (T0, T1, T2, T3, T4, T5, T6, T7));
impl_cpu_switch_constructor!(Alt8C2, Alt8, C2, (T0, T1, T2, T3, T4, T5, T6, T7));
impl_cpu_switch_constructor!(Alt8C3, Alt8, C3, (T0, T1, T2, T3, T4, T5, T6, T7));
impl_cpu_switch_constructor!(Alt8C4, Alt8, C4, (T0, T1, T2, T3, T4, T5, T6, T7));
impl_cpu_switch_constructor!(Alt8C5, Alt8, C5, (T0, T1, T2, T3, T4, T5, T6, T7));
impl_cpu_switch_constructor!(Alt8C6, Alt8, C6, (T0, T1, T2, T3, T4, T5, T6, T7));
impl_cpu_switch_constructor!(Alt8C7, Alt8, C7, (T0, T1, T2, T3, T4, T5, T6, T7));

impl<A, B> CpuFunction for crate::function::Constant<A, B>
where
    B: Clone,
{
    fn apply(&self, _input: Self::Input) -> Self::Output {
        self.value.clone()
    }
}

impl<A, B, C> CpuFunction for crate::function::Add<A, B, C>
where
    A: std::ops::Add<B, Output = C>,
{
    fn apply(&self, input: Self::Input) -> Self::Output {
        let (left, right) = input;
        left + right
    }
}

impl<A, B, C> CpuFunction for crate::function::Sub<A, B, C>
where
    A: std::ops::Sub<B, Output = C>,
{
    fn apply(&self, input: Self::Input) -> Self::Output {
        let (left, right) = input;
        left - right
    }
}

impl<A, B, C> CpuFunction for crate::function::Mul<A, B, C>
where
    A: std::ops::Mul<B, Output = C>,
{
    fn apply(&self, input: Self::Input) -> Self::Output {
        let (left, right) = input;
        left * right
    }
}

impl<A, B, C> CpuFunction for crate::function::Div<A, B, C>
where
    A: std::ops::Div<B, Output = C>,
{
    fn apply(&self, input: Self::Input) -> Self::Output {
        let (left, right) = input;
        left / right
    }
}

impl<A, B> CpuFunction for crate::function::Neg<A, B>
where
    A: std::ops::Neg<Output = B>,
{
    fn apply(&self, input: Self::Input) -> Self::Output {
        -input
    }
}

macro_rules! impl_cpu_trig_function {
    ($function:ident, $method:ident, $type:ty) => {
        impl CpuFunction for crate::function::$function<$type> {
            fn apply(&self, input: Self::Input) -> Self::Output {
                input.$method()
            }
        }
    };
}

impl_cpu_trig_function!(Sin, sin, f32);
impl_cpu_trig_function!(Sin, sin, f64);
impl_cpu_trig_function!(Cos, cos, f32);
impl_cpu_trig_function!(Cos, cos, f64);
