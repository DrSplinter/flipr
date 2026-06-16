use super::WgpuContext;

pub trait WgpuType {
    fn wgpu_type(context: &mut WgpuContext) -> String;
    fn wgpu_zero(context: &mut WgpuContext) -> String;
}

pub trait WgpuLiteral: WgpuType {
    fn wgpu_literal(&self) -> String;
}

pub trait WgpuValue: WgpuType + Sized {
    fn wgpu_size() -> u64;
    fn wgpu_encode(&self) -> Vec<u8>;
    fn wgpu_decode(bytes: &[u8]) -> Self;
}

pub(super) trait WgpuTupleField<const INDEX: usize>: WgpuType {}

pub(super) fn field_access(source: &str, index: usize) -> String {
    format!("({source}).v{index}")
}

fn type_name_fragment(name: &str) -> String {
    let mut fragment = String::new();

    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            fragment.push(character);
        } else {
            fragment.push('_');
        }
    }

    fragment
}

fn tuple_type_name(field_types: &[String]) -> String {
    let mut name = format!("Tuple{}", field_types.len());

    for field_type in field_types {
        name.push('_');
        name.push_str(&type_name_fragment(field_type));
    }

    name
}

fn tagged_type_name(base: &str, field_types: &[String]) -> String {
    let mut name = base.to_owned();

    for field_type in field_types {
        name.push('_');
        name.push_str(&type_name_fragment(field_type));
    }

    name
}

pub(super) fn tag_access(source: &str) -> String {
    format!("({source}).tag")
}

pub(super) fn alt_field_access(source: &str, index: usize) -> String {
    format!("({source}).c{index}")
}

fn format_float<T>(value: T) -> String
where
    T: std::fmt::Display,
{
    let mut source = value.to_string();

    if !source.contains('.') && !source.contains('e') && !source.contains('E') {
        source.push_str(".0");
    }

    source
}

macro_rules! impl_wgpu_scalar_type {
    ($type:ty, $name:literal, $zero:literal) => {
        impl WgpuType for $type {
            fn wgpu_type(_context: &mut WgpuContext) -> String {
                $name.to_owned()
            }

            fn wgpu_zero(_context: &mut WgpuContext) -> String {
                $zero.to_owned()
            }
        }
    };
}

impl_wgpu_scalar_type!(bool, "bool", "false");
impl_wgpu_scalar_type!(i32, "i32", "0");
impl_wgpu_scalar_type!(u32, "u32", "0u");
impl_wgpu_scalar_type!(f32, "f32", "0.0");
impl_wgpu_scalar_type!(f64, "f64", "0.0");

impl WgpuLiteral for bool {
    fn wgpu_literal(&self) -> String {
        self.to_string()
    }
}

impl WgpuLiteral for i32 {
    fn wgpu_literal(&self) -> String {
        self.to_string()
    }
}

impl WgpuLiteral for u32 {
    fn wgpu_literal(&self) -> String {
        format!("{self}u")
    }
}

impl WgpuLiteral for f32 {
    fn wgpu_literal(&self) -> String {
        format_float(*self)
    }
}

impl WgpuLiteral for f64 {
    fn wgpu_literal(&self) -> String {
        format_float(*self)
    }
}

macro_rules! impl_wgpu_value {
    ($type:ty, $size:literal) => {
        impl WgpuValue for $type {
            fn wgpu_size() -> u64 {
                $size
            }

            fn wgpu_encode(&self) -> Vec<u8> {
                self.to_ne_bytes().to_vec()
            }

            fn wgpu_decode(bytes: &[u8]) -> Self {
                let mut value = [0u8; $size];
                value.copy_from_slice(&bytes[..$size]);
                <$type>::from_ne_bytes(value)
            }
        }
    };
}

impl_wgpu_value!(i32, 4);
impl_wgpu_value!(u32, 4);
impl_wgpu_value!(f32, 4);

macro_rules! impl_wgpu_tuple_type {
    ($($type:ident),+) => {
        impl<$($type),+> WgpuType for ($($type,)+)
        where
            $($type: WgpuType,)+
        {
            fn wgpu_type(context: &mut WgpuContext) -> String {
                let field_types = vec![$($type::wgpu_type(context),)+];
                let name = tuple_type_name(&field_types);
                let fields = field_types
                    .iter()
                    .enumerate()
                    .map(|(index, field_type)| format!("    v{index}: {field_type},"))
                    .collect::<Vec<_>>()
                    .join("\n");
                let source = format!("struct {name} {{\n{fields}\n}}");

                context.define_type(name.clone(), source);
                name
            }

            fn wgpu_zero(context: &mut WgpuContext) -> String {
                let name = Self::wgpu_type(context);
                let fields = vec![$($type::wgpu_zero(context),)+];
                format!("{name}({})", fields.join(", "))
            }
        }
    };
}

macro_rules! impl_wgpu_tuple_field {
    ($index:literal, $($type:ident),+) => {
        impl<$($type),+> WgpuTupleField<$index> for ($($type,)+)
        where
            $($type: WgpuType,)+
        {
        }
    };
}

impl_wgpu_tuple_type!(A0);
impl_wgpu_tuple_field!(0, A0);

impl_wgpu_tuple_type!(A0, A1);
impl_wgpu_tuple_field!(0, A0, A1);
impl_wgpu_tuple_field!(1, A0, A1);

impl_wgpu_tuple_type!(A0, A1, A2);
impl_wgpu_tuple_field!(0, A0, A1, A2);
impl_wgpu_tuple_field!(1, A0, A1, A2);
impl_wgpu_tuple_field!(2, A0, A1, A2);

impl_wgpu_tuple_type!(A0, A1, A2, A3);
impl_wgpu_tuple_field!(0, A0, A1, A2, A3);
impl_wgpu_tuple_field!(1, A0, A1, A2, A3);
impl_wgpu_tuple_field!(2, A0, A1, A2, A3);
impl_wgpu_tuple_field!(3, A0, A1, A2, A3);

impl_wgpu_tuple_type!(A0, A1, A2, A3, A4);
impl_wgpu_tuple_field!(0, A0, A1, A2, A3, A4);
impl_wgpu_tuple_field!(1, A0, A1, A2, A3, A4);
impl_wgpu_tuple_field!(2, A0, A1, A2, A3, A4);
impl_wgpu_tuple_field!(3, A0, A1, A2, A3, A4);
impl_wgpu_tuple_field!(4, A0, A1, A2, A3, A4);

impl_wgpu_tuple_type!(A0, A1, A2, A3, A4, A5);
impl_wgpu_tuple_field!(0, A0, A1, A2, A3, A4, A5);
impl_wgpu_tuple_field!(1, A0, A1, A2, A3, A4, A5);
impl_wgpu_tuple_field!(2, A0, A1, A2, A3, A4, A5);
impl_wgpu_tuple_field!(3, A0, A1, A2, A3, A4, A5);
impl_wgpu_tuple_field!(4, A0, A1, A2, A3, A4, A5);
impl_wgpu_tuple_field!(5, A0, A1, A2, A3, A4, A5);

impl_wgpu_tuple_type!(A0, A1, A2, A3, A4, A5, A6);
impl_wgpu_tuple_field!(0, A0, A1, A2, A3, A4, A5, A6);
impl_wgpu_tuple_field!(1, A0, A1, A2, A3, A4, A5, A6);
impl_wgpu_tuple_field!(2, A0, A1, A2, A3, A4, A5, A6);
impl_wgpu_tuple_field!(3, A0, A1, A2, A3, A4, A5, A6);
impl_wgpu_tuple_field!(4, A0, A1, A2, A3, A4, A5, A6);
impl_wgpu_tuple_field!(5, A0, A1, A2, A3, A4, A5, A6);
impl_wgpu_tuple_field!(6, A0, A1, A2, A3, A4, A5, A6);

impl_wgpu_tuple_type!(A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(0, A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(1, A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(2, A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(3, A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(4, A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(5, A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(6, A0, A1, A2, A3, A4, A5, A6, A7);
impl_wgpu_tuple_field!(7, A0, A1, A2, A3, A4, A5, A6, A7);

macro_rules! impl_wgpu_tuple_value {
    ($($type:ident: $value:ident),+) => {
        impl<$($type),+> WgpuValue for ($($type,)+)
        where
            $($type: WgpuValue,)+
        {
            fn wgpu_size() -> u64 {
                0 $(+ $type::wgpu_size())+
            }

            fn wgpu_encode(&self) -> Vec<u8> {
                let ($($value,)+) = self;
                let mut bytes = Vec::with_capacity(Self::wgpu_size() as usize);

                $(bytes.extend($value.wgpu_encode());)+
                bytes
            }

            fn wgpu_decode(bytes: &[u8]) -> Self {
                let mut offset = 0usize;

                $(
                    let $value = decode_wgpu_value::<$type>(bytes, &mut offset);
                )+

                ($($value,)+)
            }
        }
    };
}

fn decode_wgpu_value<T: WgpuValue>(bytes: &[u8], offset: &mut usize) -> T {
    let size = T::wgpu_size() as usize;
    let value = T::wgpu_decode(&bytes[*offset..*offset + size]);
    *offset += size;
    value
}

impl_wgpu_tuple_value!(A0: a0);
impl_wgpu_tuple_value!(A0: a0, A1: a1);
impl_wgpu_tuple_value!(A0: a0, A1: a1, A2: a2);
impl_wgpu_tuple_value!(A0: a0, A1: a1, A2: a2, A3: a3);
impl_wgpu_tuple_value!(A0: a0, A1: a1, A2: a2, A3: a3, A4: a4);
impl_wgpu_tuple_value!(A0: a0, A1: a1, A2: a2, A3: a3, A4: a4, A5: a5);
impl_wgpu_tuple_value!(A0: a0, A1: a1, A2: a2, A3: a3, A4: a4, A5: a5, A6: a6);
impl_wgpu_tuple_value!(
    A0: a0,
    A1: a1,
    A2: a2,
    A3: a3,
    A4: a4,
    A5: a5,
    A6: a6,
    A7: a7
);

macro_rules! impl_wgpu_alt_type {
    ($name:ident, $($type:ident),+) => {
        impl<$($type),+> WgpuType for crate::function::$name<$($type),+>
        where
            $($type: WgpuType,)+
        {
            fn wgpu_type(context: &mut WgpuContext) -> String {
                let field_types = vec![$($type::wgpu_type(context),)+];
                let name = tagged_type_name(stringify!($name), &field_types);
                let mut fields = vec!["    tag: u32,".to_owned()];

                fields.extend(
                    field_types
                        .iter()
                        .enumerate()
                        .map(|(index, field_type)| format!("    c{index}: {field_type},")),
                );

                let source = format!("struct {name} {{\n{}\n}}", fields.join("\n"));
                context.define_type(name.clone(), source);
                name
            }

            fn wgpu_zero(context: &mut WgpuContext) -> String {
                let name = Self::wgpu_type(context);
                let fields = vec!["0u".to_owned(), $($type::wgpu_zero(context),)+];
                format!("{name}({})", fields.join(", "))
            }
        }
    };
}

impl_wgpu_alt_type!(Alt1, T0);
impl_wgpu_alt_type!(Alt2, T0, T1);
impl_wgpu_alt_type!(Alt3, T0, T1, T2);
impl_wgpu_alt_type!(Alt4, T0, T1, T2, T3);
impl_wgpu_alt_type!(Alt5, T0, T1, T2, T3, T4);
impl_wgpu_alt_type!(Alt6, T0, T1, T2, T3, T4, T5);
impl_wgpu_alt_type!(Alt7, T0, T1, T2, T3, T4, T5, T6);
impl_wgpu_alt_type!(Alt8, T0, T1, T2, T3, T4, T5, T6, T7);
