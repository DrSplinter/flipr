mod attribute;

use std::collections::HashMap;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::spanned::Spanned;
use syn::{
    BinOp, Expr, ExprClosure, ExprMethodCall, ItemFn, Pat, PatIdent, PatType, Type, TypeTuple,
    UnOp, parse_macro_input,
};

const MAX_TUPLE_ARITY: usize = 8;

#[proc_macro]
/// Converts a typed Rust closure into a value made out of existing
/// `flipr::function::Function` structs.
///
/// Closures with two or more parameters use a tuple as their `Function::Input`.
pub fn function(input: TokenStream) -> TokenStream {
    let closure = parse_macro_input!(input as ExprClosure);

    match expand_function(closure) {
        Ok(output) => output.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

#[proc_macro_attribute]
/// Converts a Rust function item into a constructor for a
/// `flipr::function::Function` value.
///
/// The annotated function's name is preserved as a zero-argument function.
/// Its parameters and expression body are lowered the same way as `function!`.
pub fn lazy_function(args: TokenStream, input: TokenStream) -> TokenStream {
    if !args.is_empty() {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "lazy_function does not accept arguments",
        )
        .into_compile_error()
        .into();
    }

    let item = parse_macro_input!(input as ItemFn);

    match attribute::expand_lazy_function(item) {
        Ok(output) => output.into(),
        Err(error) => error.into_compile_error().into(),
    }
}

#[derive(Clone)]
struct Binding {
    path: Vec<usize>,
    selector_input_types: Vec<TokenStream2>,
    output_type: TokenStream2,
}

struct Context {
    input_type: TokenStream2,
    bindings: HashMap<String, Binding>,
}

struct Lowered {
    function: TokenStream2,
    output_type: Option<TokenStream2>,
}

pub(crate) fn expand_function(closure: ExprClosure) -> syn::Result<TokenStream2> {
    let context = Context::new(&closure)?;
    lower_expr(&closure.body, &context)
}

impl Context {
    fn new(closure: &ExprClosure) -> syn::Result<Self> {
        let parameters = closure
            .inputs
            .iter()
            .map(typed_parameter)
            .collect::<syn::Result<Vec<_>>>()?;

        if parameters.len() > MAX_TUPLE_ARITY {
            return Err(syn::Error::new_spanned(
                &closure.inputs,
                "function! supports at most 8 closure parameters",
            ));
        }

        let input_type = input_type(&parameters);
        let mut context = Self {
            input_type,
            bindings: HashMap::new(),
        };

        match parameters.as_slice() {
            [] => {}
            [(pat, ty)] => {
                context.collect_bindings(pat, ty, Vec::new(), Vec::new())?;
            }
            parameters => {
                for (index, (pat, ty)) in parameters.iter().enumerate() {
                    context.collect_bindings(
                        pat,
                        ty,
                        vec![index],
                        vec![context.input_type.clone()],
                    )?;
                }
            }
        }

        Ok(context)
    }

    fn collect_bindings(
        &mut self,
        pat: &Pat,
        ty: &Type,
        path: Vec<usize>,
        selector_input_types: Vec<TokenStream2>,
    ) -> syn::Result<()> {
        match strip_pat_parens(pat) {
            Pat::Ident(ident) => self.collect_ident(ident, ty, path, selector_input_types),
            Pat::Tuple(tuple) => {
                if tuple.elems.len() > MAX_TUPLE_ARITY {
                    return Err(syn::Error::new_spanned(
                        tuple,
                        "function! supports tuple destructuring up to arity 8",
                    ));
                }

                let tuple_ty = tuple_type(ty)?;

                if tuple.elems.len() != tuple_ty.elems.len() {
                    return Err(syn::Error::new_spanned(
                        tuple,
                        "tuple pattern arity must match its tuple type",
                    ));
                }

                for (index, (field_pat, field_ty)) in
                    tuple.elems.iter().zip(tuple_ty.elems.iter()).enumerate()
                {
                    let mut field_path = path.clone();
                    let mut field_selector_input_types = selector_input_types.clone();

                    field_path.push(index);
                    field_selector_input_types.push(quote! { #ty });
                    self.collect_bindings(
                        field_pat,
                        field_ty,
                        field_path,
                        field_selector_input_types,
                    )?;
                }

                Ok(())
            }
            Pat::Wild(_) => Ok(()),
            pat => Err(syn::Error::new_spanned(
                pat,
                "function! only supports identifier, wildcard, and tuple parameter patterns",
            )),
        }
    }

    fn collect_ident(
        &mut self,
        ident: &PatIdent,
        ty: &Type,
        path: Vec<usize>,
        selector_input_types: Vec<TokenStream2>,
    ) -> syn::Result<()> {
        if ident.by_ref.is_some() || ident.mutability.is_some() || ident.subpat.is_some() {
            return Err(syn::Error::new_spanned(
                ident,
                "function! only supports plain identifier parameter patterns",
            ));
        }

        let key = ident.ident.to_string();
        let previous = self.bindings.insert(
            key,
            Binding {
                path,
                selector_input_types,
                output_type: quote! { #ty },
            },
        );

        if previous.is_some() {
            return Err(syn::Error::new_spanned(
                ident,
                "function! parameter binding is declared more than once",
            ));
        }

        Ok(())
    }
}

fn typed_parameter(pat: &Pat) -> syn::Result<(&Pat, &Type)> {
    match strip_pat_parens(pat) {
        Pat::Type(PatType { pat, ty, .. }) => Ok((pat.as_ref(), ty.as_ref())),
        pat => Err(syn::Error::new_spanned(
            pat,
            "function! MVP requires typed closure parameters",
        )),
    }
}

pub(crate) fn input_type(parameters: &[(&Pat, &Type)]) -> TokenStream2 {
    match parameters {
        [] => quote! { () },
        [(_, ty)] => quote! { #ty },
        parameters => {
            let types = parameters.iter().map(|(_, ty)| ty);
            quote! { (#(#types,)*) }
        }
    }
}

fn tuple_type(ty: &Type) -> syn::Result<&TypeTuple> {
    match strip_type_parens(ty) {
        Type::Tuple(tuple) => Ok(tuple),
        ty => Err(syn::Error::new_spanned(
            ty,
            "tuple destructuring requires an explicit tuple type",
        )),
    }
}

fn strip_pat_parens(pat: &Pat) -> &Pat {
    match pat {
        Pat::Paren(pat) => strip_pat_parens(&pat.pat),
        pat => pat,
    }
}

fn strip_type_parens(ty: &Type) -> &Type {
    match ty {
        Type::Paren(ty) => strip_type_parens(&ty.elem),
        Type::Group(ty) => strip_type_parens(&ty.elem),
        ty => ty,
    }
}

fn lower_expr(expr: &Expr, context: &Context) -> syn::Result<TokenStream2> {
    Ok(lower_expr_with_type(expr, context)?.function)
}

fn lower_expr_with_type(expr: &Expr, context: &Context) -> syn::Result<Lowered> {
    match expr {
        Expr::Path(path) => lower_path(expr, path, context),
        Expr::Lit(_) => Ok(Lowered {
            function: constant(expr, context),
            output_type: None,
        }),
        Expr::Binary(binary) => lower_binary(
            binary.left.as_ref(),
            &binary.op,
            binary.right.as_ref(),
            context,
        ),
        Expr::Unary(unary) => lower_unary(&unary.op, unary.expr.as_ref(), context),
        Expr::Tuple(tuple) => lower_tuple(tuple.elems.iter(), tuple.span(), context),
        Expr::Paren(paren) => lower_expr_with_type(&paren.expr, context),
        Expr::Group(group) => lower_expr_with_type(&group.expr, context),
        Expr::MethodCall(method) => lower_method_call(method, context),
        Expr::Block(block) => Err(syn::Error::new_spanned(
            block,
            "function! does not support block bodies in the MVP",
        )),
        Expr::If(expr_if) => Err(syn::Error::new_spanned(
            expr_if,
            "function! does not support if expressions yet; switch lowering is not implemented",
        )),
        Expr::Match(expr_match) => Err(syn::Error::new_spanned(
            expr_match,
            "function! does not support match expressions yet; switch lowering is not implemented",
        )),
        expr => Err(syn::Error::new_spanned(
            expr,
            "function! does not support this expression in the MVP",
        )),
    }
}

fn lower_path(original: &Expr, path: &syn::ExprPath, context: &Context) -> syn::Result<Lowered> {
    if path.qself.is_none()
        && path.path.segments.len() == 1
        && let Some(binding) = path
            .path
            .get_ident()
            .and_then(|ident| context.bindings.get(&ident.to_string()))
    {
        return Ok(Lowered {
            function: selector(binding, context)?,
            output_type: Some(binding.output_type.clone()),
        });
    }

    Ok(Lowered {
        function: constant(original, context),
        output_type: None,
    })
}

fn lower_binary(left: &Expr, op: &BinOp, right: &Expr, context: &Context) -> syn::Result<Lowered> {
    let function = match op {
        BinOp::Add(_) => quote! { ::flipr::function::add() },
        BinOp::Sub(_) => quote! { ::flipr::function::sub() },
        BinOp::Mul(_) => quote! { ::flipr::function::mul() },
        BinOp::Div(_) => quote! { ::flipr::function::div() },
        op => {
            return Err(syn::Error::new_spanned(
                op,
                "function! only supports +, -, *, and / binary operators in the MVP",
            ));
        }
    };
    let left = lower_expr(left, context)?;
    let right = lower_expr(right, context)?;
    let tuple = tuple([left, right], op.span())?;

    Ok(Lowered {
        function: then(tuple, function),
        output_type: None,
    })
}

fn lower_unary(op: &UnOp, expr: &Expr, context: &Context) -> syn::Result<Lowered> {
    let function = match op {
        UnOp::Neg(_) => quote! { ::flipr::function::neg() },
        op => {
            return Err(syn::Error::new_spanned(
                op,
                "function! only supports unary - in the MVP",
            ));
        }
    };
    let expr = lower_expr(expr, context)?;

    Ok(Lowered {
        function: then(expr, function),
        output_type: None,
    })
}

fn lower_tuple<'a>(
    elements: impl IntoIterator<Item = &'a Expr>,
    span: proc_macro2::Span,
    context: &Context,
) -> syn::Result<Lowered> {
    let elements = elements
        .into_iter()
        .map(|element| lower_expr_with_type(element, context))
        .collect::<syn::Result<Vec<_>>>()?;

    if elements.is_empty() {
        let unit = syn::parse_quote! { () };
        return Ok(Lowered {
            function: constant(&unit, context),
            output_type: Some(quote! { () }),
        });
    }

    let output_type = elements
        .iter()
        .map(|element| element.output_type.as_ref())
        .collect::<Option<Vec<_>>>()
        .map(|types| quote! { (#(#types,)*) });
    let functions = elements.into_iter().map(|element| element.function);

    Ok(Lowered {
        function: tuple(functions, span)?,
        output_type,
    })
}

fn lower_method_call(method: &ExprMethodCall, context: &Context) -> syn::Result<Lowered> {
    if !method.args.is_empty() {
        return Err(syn::Error::new_spanned(
            method,
            "function! only supports zero-argument sin() and cos() method calls in the MVP",
        ));
    }

    let receiver = lower_expr_with_type(&method.receiver, context)?;
    let Some(receiver_type) = receiver.output_type.as_ref() else {
        return Err(syn::Error::new_spanned(
            &method.receiver,
            "function! needs a known receiver type for sin() and cos() in the MVP",
        ));
    };
    let function = match method.method.to_string().as_str() {
        "sin" => quote! { ::flipr::function::real::sin::<#receiver_type>() },
        "cos" => quote! { ::flipr::function::real::cos::<#receiver_type>() },
        _ => {
            return Err(syn::Error::new_spanned(
                method,
                "function! only supports sin() and cos() method calls in the MVP",
            ));
        }
    };

    Ok(Lowered {
        function: then(receiver.function, function),
        output_type: Some(receiver_type.clone()),
    })
}

fn selector(binding: &Binding, context: &Context) -> syn::Result<TokenStream2> {
    let Some((first_index, rest_indices)) = binding.path.split_first() else {
        let input_type = &context.input_type;
        return Ok(quote! { ::flipr::function::id::<#input_type>() });
    };

    let Some((first_input_type, rest_input_types)) = binding.selector_input_types.split_first()
    else {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "internal function! selector path error",
        ));
    };

    let mut output = nth_selector(*first_index, first_input_type)?;

    for (index, input_type) in rest_indices.iter().zip(rest_input_types.iter()) {
        output = then(output, nth_selector(*index, input_type)?);
    }

    Ok(output)
}

fn nth_selector(index: usize, input_type: &TokenStream2) -> syn::Result<TokenStream2> {
    if index >= MAX_TUPLE_ARITY {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "function! supports selector paths up to arity 8",
        ));
    }

    let function = format_ident!("n{index}");
    Ok(quote! { ::flipr::function::#function::<#input_type>() })
}

fn constant(expr: &Expr, context: &Context) -> TokenStream2 {
    let input_type = &context.input_type;

    quote! { ::flipr::function::constant::<#input_type, _>(#expr) }
}

fn tuple(
    functions: impl IntoIterator<Item = TokenStream2>,
    span: proc_macro2::Span,
) -> syn::Result<TokenStream2> {
    let functions = functions.into_iter().collect::<Vec<_>>();

    if functions.len() > MAX_TUPLE_ARITY {
        return Err(syn::Error::new(
            span,
            "function! supports tuple expressions up to arity 8",
        ));
    }

    Ok(quote! { ::flipr::function::tuple((#(#functions,)*)) })
}

fn then(first: TokenStream2, next: TokenStream2) -> TokenStream2 {
    quote! { ::flipr::function::Function::then(#first, #next) }
}
