use crate::function::{Function, Switch};

use super::lower::{WgpuExpression, WgpuFunction, WgpuScope};
use super::types::{alt_field_access, tag_access};
use super::{WgpuContext, WgpuType};

fn append_switch_case<F>(
    context: &mut WgpuContext,
    scope: &mut WgpuScope,
    statement: &mut String,
    input_source: &str,
    result: &str,
    index: usize,
    function: &F,
) where
    F: WgpuFunction,
{
    let branch_input = WgpuExpression::new(alt_field_access(input_source, index));
    let mut branch_statements = Vec::new();
    let branch = function.emit(context, scope, &mut branch_statements, branch_input);

    statement.push_str(&format!(
        "if ({} == {index}u) {{\n",
        tag_access(input_source)
    ));

    for branch_statement in branch_statements {
        for line in branch_statement.lines() {
            statement.push_str("    ");
            statement.push_str(line);
            statement.push('\n');
        }
    }

    statement.push_str(&format!("    {result} = {};\n", branch.source));
    statement.push_str("}\n");
}

macro_rules! impl_wgpu_switch {
    ($switch:ident, $first_type:ident: $first_value:ident => $first_index:literal) => {
        impl<$first_type> WgpuFunction for Switch<($first_type,)>
        where
            $first_type: WgpuFunction,
            <Self as Function>::Output: WgpuType,
        {
            fn emit(
                &self,
                context: &mut WgpuContext,
                scope: &mut WgpuScope,
                statements: &mut Vec<String>,
                input: WgpuExpression,
            ) -> WgpuExpression {
                let ($first_value,) = &self.functions;
                let output_type = <<Self as Function>::Output as WgpuType>::wgpu_type(context);
                let result = scope.variable("switch_result");
                let mut statement = format!("var {result}: {output_type};\n");

                append_switch_case(
                    context,
                    scope,
                    &mut statement,
                    &input.source,
                    &result,
                    $first_index,
                    $first_value,
                );

                statements.push(statement.trim_end().to_owned());
                WgpuExpression::new(result)
            }
        }
    };
    ($switch:ident, $first_type:ident: $first_value:ident => $first_index:literal, $($rest_type:ident: $rest_value:ident => $rest_index:literal),+) => {
        impl<$first_type, $($rest_type),+> WgpuFunction for Switch<($first_type, $($rest_type,)+)>
        where
            $first_type: WgpuFunction,
            $($rest_type: WgpuFunction<Output = <$first_type as Function>::Output>,)+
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
                let output_type = <<Self as Function>::Output as WgpuType>::wgpu_type(context);
                let result = scope.variable("switch_result");
                let mut statement = format!("var {result}: {output_type};\n");

                append_switch_case(
                    context,
                    scope,
                    &mut statement,
                    &input.source,
                    &result,
                    $first_index,
                    $first_value,
                );

                $(
                    append_switch_case(
                        context,
                        scope,
                        &mut statement,
                        &input.source,
                        &result,
                        $rest_index,
                        $rest_value,
                    );
                )+

                statements.push(statement.trim_end().to_owned());
                WgpuExpression::new(result)
            }
        }
    };
}

impl_wgpu_switch!(Alt1, F0: f0 => 0);
impl_wgpu_switch!(Alt2, F0: f0 => 0, F1: f1 => 1);
impl_wgpu_switch!(Alt3, F0: f0 => 0, F1: f1 => 1, F2: f2 => 2);
impl_wgpu_switch!(Alt4, F0: f0 => 0, F1: f1 => 1, F2: f2 => 2, F3: f3 => 3);
impl_wgpu_switch!(Alt5, F0: f0 => 0, F1: f1 => 1, F2: f2 => 2, F3: f3 => 3, F4: f4 => 4);
impl_wgpu_switch!(Alt6, F0: f0 => 0, F1: f1 => 1, F2: f2 => 2, F3: f3 => 3, F4: f4 => 4, F5: f5 => 5);
impl_wgpu_switch!(Alt7, F0: f0 => 0, F1: f1 => 1, F2: f2 => 2, F3: f3 => 3, F4: f4 => 4, F5: f5 => 5, F6: f6 => 6);
impl_wgpu_switch!(Alt8, F0: f0 => 0, F1: f1 => 1, F2: f2 => 2, F3: f3 => 3, F4: f4 => 4, F5: f5 => 5, F6: f6 => 6, F7: f7 => 7);
