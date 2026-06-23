#[test]
fn test_cpu_function() {
    use flipr::function::{CpuFunction, Function, constant, id};

    let f = id().then(constant(69i32));
    let compiled = f.compile();
    let result = compiled(42i32);
    assert_eq!(result, 69i32);
}

#[test]
fn test_cpu_tuple_function() {
    use flipr::function::{CpuFunction, FunctionTuple, constant, id};

    let f = (constant(69i32), id()).tuple();
    let compiled = f.compile();
    let result = compiled(42i32);
    assert_eq!(result, (69i32, 42i32));
}

#[test]
fn test_cpu_tuple_then_function() {
    use flipr::function::{CpuFunction, Function, FunctionTuple, add, n0, n1};

    let f = (n0(), n1()).tuple().then(add());
    let compiled = f.compile();
    let result = compiled((27i32, 42i32));
    assert_eq!(result, 69i32);
}

#[test]
fn test_cpu_num_sub_function() {
    use flipr::function::num::sub;
    use flipr::function::{CpuFunction, Function, FunctionTuple, n0, n1};

    let f = (n0(), n1()).tuple().then(sub());
    let compiled = f.compile();
    let result = compiled((69i32, 27i32));
    assert_eq!(result, 42i32);
}

#[test]
fn test_cpu_real_sin_function() {
    use flipr::function::CpuFunction;
    use flipr::function::real::sin;

    let compiled = sin::<f64>().compile();
    let result: f64 = compiled(std::f64::consts::FRAC_PI_2);
    assert!((result - 1.0).abs() < 1e-12);
}

#[test]
fn test_cpu_macro_unary_function() {
    use flipr::function::CpuFunction;

    let f = flipr::function!(|value: i32| value + 1);
    let compiled = f.compile();
    let result = compiled(41i32);

    assert_eq!(result, 42i32);
}

#[test]
fn test_cpu_macro_tupled_function() {
    use flipr::function::{CpuFunction, function};

    let f = function!(|(left, right): (i32, i32)| left + right);
    let compiled = f.compile();
    let result = compiled((27i32, 42i32));

    assert_eq!(result, 69i32);
}

#[test]
fn test_cpu_macro_nested_tupled_function() {
    use flipr::function::{CpuFunction, function};

    let f = function!(|head: i32, (left, right): (i32, i32)| head + left * right);
    let compiled = f.compile();
    let result = compiled((3i32, (6i32, 11i32)));

    assert_eq!(result, 69i32);
}

#[test]
fn test_cpu_macro_multi_arg_function() {
    use flipr::function::{CpuFunction, function};

    let f = function!(|left: i32, right: i32| left + right);
    let compiled = f.compile();
    let result = compiled((27i32, 42i32));

    assert_eq!(result, 69i32);
}

#[test]
fn test_cpu_macro_repeated_parameter_function() {
    use flipr::function::{CpuFunction, function};

    let f = function!(|value: i32| value + value);
    let compiled = f.compile();
    let result = compiled(21i32);

    assert_eq!(result, 42i32);
}

#[test]
fn test_cpu_macro_capturing_function() {
    use flipr::function::{CpuFunction, function};

    let offset = 27i32;
    let f = function!(move |value: i32| value + offset);
    let compiled = f.compile();
    let result = compiled(42i32);

    assert_eq!(result, 69i32);
}

#[test]
fn test_cpu_macro_method_function() {
    use flipr::function::{CpuFunction, function};

    let f = function!(|value: f64| value.sin());
    let compiled = f.compile();
    let result: f64 = compiled(std::f64::consts::FRAC_PI_2);

    assert!((result - 1.0).abs() < 1e-12);
}

#[flipr::lazy_function]
fn add_attribute(left: i32, right: i32) -> i32 {
    left + right
}

#[test]
fn test_cpu_attribute_macro_function() {
    use flipr::function::CpuFunction;

    let compiled = add_attribute().compile();
    let result = compiled((27i32, 42i32));

    assert_eq!(result, 69i32);
}

mod nested_attribute_macro {
    use flipr::function::lazy_function;

    #[lazy_function]
    fn square_plus_one(value: i32) -> i32 {
        value * value + 1
    }

    #[test]
    fn test_cpu_attribute_macro_from_function_module() {
        use flipr::function::CpuFunction;

        let compiled = square_plus_one().compile();
        let result = compiled(8i32);

        assert_eq!(result, 65i32);
    }
}

#[test]
fn test_cpu_switch_function() {
    use flipr::function::{CpuFunction, Function, FunctionTuple, alt2_0, alt2_1, constant, id};

    let f1 = alt2_0().then((id(), constant::<bool, _>(42i32)).switch());
    let f2 = alt2_1().then((id(), constant(42i32)).switch());

    let left = f1.compile();
    let right = f2.compile();

    assert_eq!(left(69i32), 69i32);
    assert_eq!(right(true), 42i32);
}

#[test]
fn test_wgpu_macro_arithmetic_compile_and_call() {
    use flipr::function::{WgpuFunction, function};

    let Some(mut context) = wgpu_context() else {
        return;
    };
    let compiled =
        function!(|left: i32, right: i32| left + right).compile(&mut context, "macro_add");
    let result: i32 = compiled.call(&context, (27i32, 42i32)).unwrap();

    assert_eq!(compiled.input_type(), "Tuple2_i32_i32");
    assert_eq!(compiled.output_type(), "i32");
    assert_eq!(result, 69i32);
}

fn wgpu_context() -> Option<flipr::function::WgpuContext> {
    flipr::function::WgpuContext::new().ok()
}

#[test]
fn test_wgpu_function_compile_and_call() {
    use flipr::function::{Function, WgpuFunction, constant, id};

    let Some(mut context) = wgpu_context() else {
        return;
    };
    let f = id::<i32>().then(constant(69i32));
    let compiled = f.compile(&mut context, "always_69");
    let result: i32 = compiled.call(&context, 42i32).unwrap();

    assert_eq!(compiled.name(), "always_69");
    assert_eq!(compiled.input_type(), "i32");
    assert_eq!(compiled.output_type(), "i32");
    assert_eq!(compiled.entry_point(), "flipr_entry");
    assert_eq!(result, 69i32);
}

#[test]
fn test_wgpu_tuple_arithmetic_compile_and_call() {
    use flipr::function::{WgpuFunction, add};

    let Some(mut context) = wgpu_context() else {
        return;
    };
    let compiled = add::<i32, i32, i32>().compile(&mut context, "add_pair");
    let result: i32 = compiled.call(&context, (27i32, 42i32)).unwrap();

    assert_eq!(compiled.input_type(), "Tuple2_i32_i32");
    assert_eq!(compiled.output_type(), "i32");
    assert_eq!(result, 69i32);
}

#[test]
fn test_wgpu_switch_function_compile_and_call() {
    use flipr::function::{Function, FunctionTuple, WgpuFunction, alt2_0, constant, id};

    let Some(mut context) = wgpu_context() else {
        return;
    };
    let f = alt2_0().then((id(), constant::<bool, _>(42i32)).switch());
    let compiled = f.compile(&mut context, "switch_left");
    let result: i32 = compiled.call(&context, 69i32).unwrap();

    assert_eq!(compiled.input_type(), "i32");
    assert_eq!(compiled.output_type(), "i32");
    assert_eq!(result, 69i32);
}
