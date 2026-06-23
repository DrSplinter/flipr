use proc_macro2::TokenStream as TokenStream2;
use quote::quote;
use syn::{Expr, ExprClosure, FnArg, ItemFn, Pat, PatType, ReturnType, Type};

pub(crate) fn expand_lazy_function(item: ItemFn) -> syn::Result<TokenStream2> {
    validate_lazy_function_signature(&item)?;

    let attrs = item.attrs;
    let vis = item.vis;
    let name = item.sig.ident;
    let parameters = item
        .sig
        .inputs
        .iter()
        .map(typed_fn_parameter)
        .collect::<syn::Result<Vec<_>>>()?;
    let input_type = crate::input_type(&parameters);
    let output_type = return_type(&item.sig.output);
    let closure_inputs = item
        .sig
        .inputs
        .iter()
        .map(closure_parameter)
        .collect::<syn::Result<Vec<_>>>()?;
    let body = function_body_expr(&item.block)?;
    let closure: ExprClosure = syn::parse_quote! { |#(#closure_inputs),*| #body };
    let function = crate::expand_function(closure)?;

    Ok(quote! {
        #(#attrs)*
        #vis fn #name() -> impl ::flipr::function::CpuFunction<Input = #input_type, Output = #output_type> {
            #function
        }
    })
}

fn validate_lazy_function_signature(item: &ItemFn) -> syn::Result<()> {
    let signature = &item.sig;

    if signature.constness.is_some() {
        return Err(syn::Error::new_spanned(
            signature.constness,
            "lazy_function does not support const functions",
        ));
    }

    if signature.asyncness.is_some() {
        return Err(syn::Error::new_spanned(
            signature.asyncness,
            "lazy_function does not support async functions",
        ));
    }

    if signature.unsafety.is_some() {
        return Err(syn::Error::new_spanned(
            signature.unsafety,
            "lazy_function does not support unsafe functions",
        ));
    }

    if signature.abi.is_some() {
        return Err(syn::Error::new_spanned(
            &signature.abi,
            "lazy_function does not support extern functions",
        ));
    }

    if !signature.generics.params.is_empty() || signature.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &signature.generics,
            "lazy_function does not support generic functions yet",
        ));
    }

    if signature.variadic.is_some() {
        return Err(syn::Error::new_spanned(
            &signature.variadic,
            "lazy_function does not support variadic functions",
        ));
    }

    Ok(())
}

fn typed_fn_parameter(arg: &FnArg) -> syn::Result<(&Pat, &Type)> {
    match arg {
        FnArg::Typed(PatType { pat, ty, .. }) => Ok((pat.as_ref(), ty.as_ref())),
        FnArg::Receiver(receiver) => Err(syn::Error::new_spanned(
            receiver,
            "lazy_function only supports free functions",
        )),
    }
}

fn closure_parameter(arg: &FnArg) -> syn::Result<Pat> {
    match arg {
        FnArg::Typed(parameter) => Ok(Pat::Type(parameter.clone())),
        FnArg::Receiver(receiver) => Err(syn::Error::new_spanned(
            receiver,
            "lazy_function only supports free functions",
        )),
    }
}

fn return_type(return_type: &ReturnType) -> TokenStream2 {
    match return_type {
        ReturnType::Default => quote! { () },
        ReturnType::Type(_, ty) => quote! { #ty },
    }
}

fn function_body_expr(block: &syn::Block) -> syn::Result<&Expr> {
    match block.stmts.as_slice() {
        [syn::Stmt::Expr(expr, None)] => Ok(expr),
        _ => Err(syn::Error::new_spanned(
            block,
            "lazy_function only supports a single expression body in the MVP",
        )),
    }
}
