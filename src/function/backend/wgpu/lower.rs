use crate::function::{Function, Identity, Then, Tuple, TupleElement};

use super::context::WgpuCompiledFunction;
use super::types::{WgpuLiteral, WgpuTupleField, field_access};
use super::{WgpuContext, WgpuType, WgpuValue};

pub trait WgpuFunction: Function {
    fn emit(
        &self,
        context: &mut WgpuContext,
        scope: &mut WgpuScope,
        statements: &mut Vec<String>,
        input: WgpuExpression,
    ) -> WgpuExpression;

    fn compile<Name>(self, context: &mut WgpuContext, name: Name) -> WgpuCompiledFunction
    where
        Self: Sized,
        Self::Input: WgpuValue,
        Self::Output: WgpuValue,
        Name: Into<String>,
    {
        let name = name.into();
        let input_type = <Self::Input as WgpuType>::wgpu_type(context);
        let output_type = <Self::Output as WgpuType>::wgpu_type(context);
        let input_size = <Self::Input as WgpuValue>::wgpu_size();
        let output_size = <Self::Output as WgpuValue>::wgpu_size();
        let mut scope = WgpuScope::new();
        let mut statements = Vec::new();
        let output = self.emit(
            context,
            &mut scope,
            &mut statements,
            WgpuExpression::new("input"),
        );
        let function_source = render_function(&name, &input_type, &output_type, statements, output);
        let shader_source =
            context.shader_source(&name, &input_type, &output_type, &function_source);
        let function = WgpuCompiledFunction::new(
            context,
            name,
            input_type,
            output_type,
            shader_source,
            input_size,
            output_size,
        );

        context.define_function(function.clone());
        function
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WgpuExpression {
    pub(super) source: String,
}

impl WgpuExpression {
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
        }
    }

    pub fn source(&self) -> &str {
        &self.source
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WgpuScope {
    next_id: usize,
}

impl WgpuScope {
    fn new() -> Self {
        Self::default()
    }

    pub fn variable(&mut self, prefix: &str) -> String {
        let variable = format!("{prefix}_{}", self.next_id);
        self.next_id += 1;
        variable
    }
}

fn render_function(
    name: &str,
    input_type: &str,
    output_type: &str,
    statements: Vec<String>,
    output: WgpuExpression,
) -> String {
    let mut lines = vec![format!(
        "fn {name}(input: {input_type}) -> {output_type} {{"
    )];

    for statement in statements {
        for line in statement.lines() {
            lines.push(format!("    {line}"));
        }
    }

    lines.push(format!("    return {};", output.source));
    lines.push("}".to_owned());
    lines.join("\n")
}

fn tuple_constructor(output_type: String, fields: Vec<String>) -> WgpuExpression {
    WgpuExpression::new(format!("{output_type}({})", fields.join(", ")))
}

fn binary_expression(input: &WgpuExpression, operator: &str) -> WgpuExpression {
    let left = field_access(&input.source, 0);
    let right = field_access(&input.source, 1);
    WgpuExpression::new(format!("({left} {operator} {right})"))
}

impl<T> WgpuFunction for Identity<T>
where
    T: WgpuType,
{
    fn emit(
        &self,
        _context: &mut WgpuContext,
        _scope: &mut WgpuScope,
        _statements: &mut Vec<String>,
        input: WgpuExpression,
    ) -> WgpuExpression {
        input
    }
}

impl<F1, F2> WgpuFunction for Then<F1, F2>
where
    F1: WgpuFunction,
    F2: WgpuFunction<Input = F1::Output>,
{
    fn emit(
        &self,
        context: &mut WgpuContext,
        scope: &mut WgpuScope,
        statements: &mut Vec<String>,
        input: WgpuExpression,
    ) -> WgpuExpression {
        let first = self.first.emit(context, scope, statements, input);
        self.next.emit(context, scope, statements, first)
    }
}

macro_rules! impl_wgpu_tuple {
    ($first_type:ident: $first_value:ident) => {
        impl<$first_type> WgpuFunction for Tuple<($first_type,)>
        where
            $first_type: WgpuFunction,
            <$first_type as Function>::Output: WgpuType,
        {
            fn emit(
                &self,
                context: &mut WgpuContext,
                scope: &mut WgpuScope,
                statements: &mut Vec<String>,
                input: WgpuExpression,
            ) -> WgpuExpression {
                let ($first_value,) = &self.functions;
                let field = $first_value.emit(context, scope, statements, input);
                let output_type = <<Self as Function>::Output as WgpuType>::wgpu_type(context);

                tuple_constructor(output_type, vec![field.source])
            }
        }
    };
    ($first_type:ident: $first_value:ident, $($rest_type:ident: $rest_value:ident),+) => {
        impl<$first_type, $($rest_type),+> WgpuFunction for Tuple<($first_type, $($rest_type,)+)>
        where
            $first_type: WgpuFunction,
            $($rest_type: WgpuFunction<Input = <$first_type as Function>::Input>,)+
            <$first_type as Function>::Input: Clone,
            <Self as Function>::Output: WgpuType,
        {
            fn emit(
                &self,
                context: &mut WgpuContext,
                scope: &mut WgpuScope,
                statements: &mut Vec<String>,
                input: WgpuExpression,
            ) -> WgpuExpression {
                let ($first_value, $($rest_value,)+) = &self.functions;
                let mut fields = Vec::new();
                let first = $first_value.emit(context, scope, statements, input.clone());

                fields.push(first.source);

                $(
                    let next = $rest_value.emit(context, scope, statements, input.clone());
                    fields.push(next.source);
                )+

                let output_type = <<Self as Function>::Output as WgpuType>::wgpu_type(context);
                tuple_constructor(output_type, fields)
            }
        }
    };
}

impl_wgpu_tuple!(F0: f0);
impl_wgpu_tuple!(F0: f0, F1: f1);
impl_wgpu_tuple!(F0: f0, F1: f1, F2: f2);
impl_wgpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3);
impl_wgpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4);
impl_wgpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4, F5: f5);
impl_wgpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4, F5: f5, F6: f6);
impl_wgpu_tuple!(F0: f0, F1: f1, F2: f2, F3: f3, F4: f4, F5: f5, F6: f6, F7: f7);

macro_rules! impl_wgpu_selector {
    ($name:ident, $index:literal) => {
        impl<Input> WgpuFunction for crate::function::$name<Input>
        where
            Input: TupleElement<$index> + WgpuTupleField<$index>,
            <Input as TupleElement<$index>>::Element: WgpuType,
        {
            fn emit(
                &self,
                _context: &mut WgpuContext,
                _scope: &mut WgpuScope,
                _statements: &mut Vec<String>,
                input: WgpuExpression,
            ) -> WgpuExpression {
                WgpuExpression::new(field_access(&input.source, $index))
            }
        }
    };
}

impl_wgpu_selector!(N0, 0);
impl_wgpu_selector!(N1, 1);
impl_wgpu_selector!(N2, 2);
impl_wgpu_selector!(N3, 3);
impl_wgpu_selector!(N4, 4);
impl_wgpu_selector!(N5, 5);
impl_wgpu_selector!(N6, 6);
impl_wgpu_selector!(N7, 7);

impl<A, B> WgpuFunction for crate::function::Constant<A, B>
where
    A: WgpuType,
    B: WgpuLiteral + Clone,
{
    fn emit(
        &self,
        _context: &mut WgpuContext,
        _scope: &mut WgpuScope,
        _statements: &mut Vec<String>,
        _input: WgpuExpression,
    ) -> WgpuExpression {
        WgpuExpression::new(self.value.wgpu_literal())
    }
}

macro_rules! impl_wgpu_binary_function {
    ($function:ident, $bound:ident, $operator:literal) => {
        impl<A, B, C> WgpuFunction for crate::function::$function<A, B, C>
        where
            A: std::ops::$bound<B, Output = C> + WgpuType,
            B: WgpuType,
            C: WgpuType,
        {
            fn emit(
                &self,
                _context: &mut WgpuContext,
                _scope: &mut WgpuScope,
                _statements: &mut Vec<String>,
                input: WgpuExpression,
            ) -> WgpuExpression {
                binary_expression(&input, $operator)
            }
        }
    };
}

impl_wgpu_binary_function!(Add, Add, "+");
impl_wgpu_binary_function!(Sub, Sub, "-");
impl_wgpu_binary_function!(Mul, Mul, "*");
impl_wgpu_binary_function!(Div, Div, "/");

impl<A, B> WgpuFunction for crate::function::Neg<A, B>
where
    A: std::ops::Neg<Output = B> + WgpuType,
    B: WgpuType,
{
    fn emit(
        &self,
        _context: &mut WgpuContext,
        _scope: &mut WgpuScope,
        _statements: &mut Vec<String>,
        input: WgpuExpression,
    ) -> WgpuExpression {
        WgpuExpression::new(format!("(-{})", input.source))
    }
}

macro_rules! impl_wgpu_trig_function {
    ($function:ident, $method:literal, $type:ty) => {
        impl WgpuFunction for crate::function::$function<$type> {
            fn emit(
                &self,
                _context: &mut WgpuContext,
                _scope: &mut WgpuScope,
                _statements: &mut Vec<String>,
                input: WgpuExpression,
            ) -> WgpuExpression {
                WgpuExpression::new(format!("{}({})", $method, input.source))
            }
        }
    };
}

impl_wgpu_trig_function!(Sin, "sin", f32);
impl_wgpu_trig_function!(Sin, "sin", f64);
impl_wgpu_trig_function!(Cos, "cos", f32);
impl_wgpu_trig_function!(Cos, "cos", f64);
