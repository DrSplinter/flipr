use crate::function::Function;

use super::lower::{WgpuExpression, WgpuFunction, WgpuScope};
use super::{WgpuContext, WgpuType};

macro_rules! constructor_field {
    ($context:ident, $input_source:ident, input) => {
        $input_source.clone()
    };
    ($context:ident, $input_source:ident, (zero $type:ident)) => {
        $type::wgpu_zero($context)
    };
}

macro_rules! impl_wgpu_switch_constructor {
    ($name:ident, $tag:literal, ($($type:ident),+), [$($field:tt),+]) => {
        impl<$($type),+> WgpuFunction for crate::function::$name<$($type),+>
        where
            $($type: WgpuType,)+
            <Self as Function>::Output: WgpuType,
        {
            fn emit(
                &self,
                context: &mut WgpuContext,
                _scope: &mut WgpuScope,
                _statements: &mut Vec<String>,
                input: WgpuExpression,
            ) -> WgpuExpression {
                let output_type = <<Self as Function>::Output as WgpuType>::wgpu_type(context);
                let input_source = input.source;
                let fields = vec![
                    format!("{}u", $tag),
                    $(constructor_field!(context, input_source, $field),)+
                ];

                WgpuExpression::new(format!("{output_type}({})", fields.join(", ")))
            }
        }
    };
}

impl_wgpu_switch_constructor!(Alt1C0, 0, (T0), [input]);

impl_wgpu_switch_constructor!(Alt2C0, 0, (T0, T1), [input, (zero T1)]);
impl_wgpu_switch_constructor!(Alt2C1, 1, (T0, T1), [(zero T0), input]);

impl_wgpu_switch_constructor!(Alt3C0, 0, (T0, T1, T2), [input, (zero T1), (zero T2)]);
impl_wgpu_switch_constructor!(Alt3C1, 1, (T0, T1, T2), [(zero T0), input, (zero T2)]);
impl_wgpu_switch_constructor!(Alt3C2, 2, (T0, T1, T2), [(zero T0), (zero T1), input]);

impl_wgpu_switch_constructor!(Alt4C0, 0, (T0, T1, T2, T3), [input, (zero T1), (zero T2), (zero T3)]);
impl_wgpu_switch_constructor!(Alt4C1, 1, (T0, T1, T2, T3), [(zero T0), input, (zero T2), (zero T3)]);
impl_wgpu_switch_constructor!(Alt4C2, 2, (T0, T1, T2, T3), [(zero T0), (zero T1), input, (zero T3)]);
impl_wgpu_switch_constructor!(Alt4C3, 3, (T0, T1, T2, T3), [(zero T0), (zero T1), (zero T2), input]);

impl_wgpu_switch_constructor!(Alt5C0, 0, (T0, T1, T2, T3, T4), [input, (zero T1), (zero T2), (zero T3), (zero T4)]);
impl_wgpu_switch_constructor!(Alt5C1, 1, (T0, T1, T2, T3, T4), [(zero T0), input, (zero T2), (zero T3), (zero T4)]);
impl_wgpu_switch_constructor!(Alt5C2, 2, (T0, T1, T2, T3, T4), [(zero T0), (zero T1), input, (zero T3), (zero T4)]);
impl_wgpu_switch_constructor!(Alt5C3, 3, (T0, T1, T2, T3, T4), [(zero T0), (zero T1), (zero T2), input, (zero T4)]);
impl_wgpu_switch_constructor!(Alt5C4, 4, (T0, T1, T2, T3, T4), [(zero T0), (zero T1), (zero T2), (zero T3), input]);

impl_wgpu_switch_constructor!(Alt6C0, 0, (T0, T1, T2, T3, T4, T5), [input, (zero T1), (zero T2), (zero T3), (zero T4), (zero T5)]);
impl_wgpu_switch_constructor!(Alt6C1, 1, (T0, T1, T2, T3, T4, T5), [(zero T0), input, (zero T2), (zero T3), (zero T4), (zero T5)]);
impl_wgpu_switch_constructor!(Alt6C2, 2, (T0, T1, T2, T3, T4, T5), [(zero T0), (zero T1), input, (zero T3), (zero T4), (zero T5)]);
impl_wgpu_switch_constructor!(Alt6C3, 3, (T0, T1, T2, T3, T4, T5), [(zero T0), (zero T1), (zero T2), input, (zero T4), (zero T5)]);
impl_wgpu_switch_constructor!(Alt6C4, 4, (T0, T1, T2, T3, T4, T5), [(zero T0), (zero T1), (zero T2), (zero T3), input, (zero T5)]);
impl_wgpu_switch_constructor!(Alt6C5, 5, (T0, T1, T2, T3, T4, T5), [(zero T0), (zero T1), (zero T2), (zero T3), (zero T4), input]);

impl_wgpu_switch_constructor!(Alt7C0, 0, (T0, T1, T2, T3, T4, T5, T6), [input, (zero T1), (zero T2), (zero T3), (zero T4), (zero T5), (zero T6)]);
impl_wgpu_switch_constructor!(Alt7C1, 1, (T0, T1, T2, T3, T4, T5, T6), [(zero T0), input, (zero T2), (zero T3), (zero T4), (zero T5), (zero T6)]);
impl_wgpu_switch_constructor!(Alt7C2, 2, (T0, T1, T2, T3, T4, T5, T6), [(zero T0), (zero T1), input, (zero T3), (zero T4), (zero T5), (zero T6)]);
impl_wgpu_switch_constructor!(Alt7C3, 3, (T0, T1, T2, T3, T4, T5, T6), [(zero T0), (zero T1), (zero T2), input, (zero T4), (zero T5), (zero T6)]);
impl_wgpu_switch_constructor!(Alt7C4, 4, (T0, T1, T2, T3, T4, T5, T6), [(zero T0), (zero T1), (zero T2), (zero T3), input, (zero T5), (zero T6)]);
impl_wgpu_switch_constructor!(Alt7C5, 5, (T0, T1, T2, T3, T4, T5, T6), [(zero T0), (zero T1), (zero T2), (zero T3), (zero T4), input, (zero T6)]);
impl_wgpu_switch_constructor!(Alt7C6, 6, (T0, T1, T2, T3, T4, T5, T6), [(zero T0), (zero T1), (zero T2), (zero T3), (zero T4), (zero T5), input]);

impl_wgpu_switch_constructor!(Alt8C0, 0, (T0, T1, T2, T3, T4, T5, T6, T7), [input, (zero T1), (zero T2), (zero T3), (zero T4), (zero T5), (zero T6), (zero T7)]);
impl_wgpu_switch_constructor!(Alt8C1, 1, (T0, T1, T2, T3, T4, T5, T6, T7), [(zero T0), input, (zero T2), (zero T3), (zero T4), (zero T5), (zero T6), (zero T7)]);
impl_wgpu_switch_constructor!(Alt8C2, 2, (T0, T1, T2, T3, T4, T5, T6, T7), [(zero T0), (zero T1), input, (zero T3), (zero T4), (zero T5), (zero T6), (zero T7)]);
impl_wgpu_switch_constructor!(Alt8C3, 3, (T0, T1, T2, T3, T4, T5, T6, T7), [(zero T0), (zero T1), (zero T2), input, (zero T4), (zero T5), (zero T6), (zero T7)]);
impl_wgpu_switch_constructor!(Alt8C4, 4, (T0, T1, T2, T3, T4, T5, T6, T7), [(zero T0), (zero T1), (zero T2), (zero T3), input, (zero T5), (zero T6), (zero T7)]);
impl_wgpu_switch_constructor!(Alt8C5, 5, (T0, T1, T2, T3, T4, T5, T6, T7), [(zero T0), (zero T1), (zero T2), (zero T3), (zero T4), input, (zero T6), (zero T7)]);
impl_wgpu_switch_constructor!(Alt8C6, 6, (T0, T1, T2, T3, T4, T5, T6, T7), [(zero T0), (zero T1), (zero T2), (zero T3), (zero T4), (zero T5), input, (zero T7)]);
impl_wgpu_switch_constructor!(Alt8C7, 7, (T0, T1, T2, T3, T4, T5, T6, T7), [(zero T0), (zero T1), (zero T2), (zero T3), (zero T4), (zero T5), (zero T6), input]);
