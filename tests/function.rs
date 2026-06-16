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
fn test_cpu_switch_function() {
    use flipr::function::{CpuFunction, Function, FunctionTuple, alt2_0, alt2_1, constant, id};

    let f1 = alt2_0().then((id(), constant::<bool, _>(42i32)).switch());
    let f2 = alt2_1().then((id(), constant(42i32)).switch());

    let left = f1.compile();
    let right = f2.compile();

    assert_eq!(left(69i32), 69i32);
    assert_eq!(right(true), 42i32);
}
