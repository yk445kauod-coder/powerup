//! The `#[powerup]` attribute macro.
//!
//! Add it to a sync or async Rust function and it is registered in
//! `powerup_core::registry` with metadata derived from the function:
//!
//! - the powerup name is the function name in kebab-case,
//! - the description is the function's doc comment,
//! - the parameters are the function parameters, passed as JSON arguments.
//!
//! The function itself is kept and can still be called normally.
//!
//! ```ignore
//! /// Adds two numbers.
//! #[powerup]
//! fn add(a: i64, b: i64) -> i64 {
//!     a + b
//! }
//! ```
//!
//! Parameters need to be owned types that implement `DeserializeOwned`.
//! Return values need to implement `Serialize`; returning `Result<T, E>` is
//! supported when `E` implements `Display`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{
    Expr, ExprLit, FnArg, ItemFn, Lit, LitStr, Meta, MetaNameValue, Pat, ReturnType, Token, Type,
};

#[proc_macro_attribute]
pub fn powerup(attr: TokenStream, item: TokenStream) -> TokenStream {
    let function = syn::parse_macro_input!(item as ItemFn);
    match expand(attr.into(), &function) {
        Ok(tokens) => tokens.into(),
        Err(error) => {
            let compile_error = error.to_compile_error();
            quote! {
                #function
                #compile_error
            }
            .into()
        }
    }
}

#[derive(Default)]
struct Options {
    name: Option<String>,
    description: Option<String>,
}

fn expand(attr: TokenStream2, function: &ItemFn) -> syn::Result<TokenStream2> {
    let options = parse_options(attr)?;
    reject_unsupported(function)?;

    let function_ident = &function.sig.ident;
    let powerup_name = match options.name {
        Some(name) => name,
        None => function_ident.to_string().replace('_', "-").to_lowercase(),
    };
    validate_name(&powerup_name, function_ident.span())?;

    let description = options
        .description
        .unwrap_or_else(|| doc_description(&function.attrs));

    let mut parameters = Vec::new();
    for input in &function.sig.inputs {
        match input {
            FnArg::Receiver(receiver) => {
                return Err(syn::Error::new_spanned(
                    receiver,
                    "powerup functions cannot take `self`; use a free function instead",
                ));
            }
            FnArg::Typed(pat_type) => {
                let Pat::Ident(pattern) = &*pat_type.pat else {
                    return Err(syn::Error::new_spanned(
                        &pat_type.pat,
                        "powerup parameters must be simple names, not patterns",
                    ));
                };
                if pattern.subpat.is_some() || pattern.by_ref.is_some() {
                    return Err(syn::Error::new_spanned(
                        pattern,
                        "powerup parameters must be simple names, not patterns",
                    ));
                }
                if matches!(&*pat_type.ty, Type::Reference(_) | Type::ImplTrait(_)) {
                    return Err(syn::Error::new_spanned(
                        &pat_type.ty,
                        "powerup parameters must be owned values such as `String` or `Vec<String>`",
                    ));
                }
                parameters.push((pattern.ident.clone(), pat_type.ty.clone()));
            }
        }
    }

    let argument_names = parameters
        .iter()
        .map(|(ident, _)| LitStr::new(&ident.to_string(), ident.span()))
        .collect::<Vec<_>>();
    let argument_idents = parameters
        .iter()
        .map(|(ident, _)| ident.clone())
        .collect::<Vec<_>>();
    let argument_types = parameters
        .iter()
        .map(|(_, ty)| ty.clone())
        .collect::<Vec<_>>();
    let parameter_name_literals = parameters
        .iter()
        .map(|(ident, _)| LitStr::new(&ident.to_string(), ident.span()))
        .collect::<Vec<_>>();

    let bind_arguments = argument_idents
        .iter()
        .zip(&argument_names)
        .zip(&argument_types)
        .map(|((ident, name), ty)| {
            quote! {
                let #ident: #ty = ::powerup_core::__private::arg(&__args, #name)?;
            }
        });

    let await_call = if function.sig.asyncness.is_some() {
        quote!(.await)
    } else {
        quote!()
    };

    let call = quote! {
        super::#function_ident(#(#argument_idents),*) #await_call
    };

    let body = if returns_result(&function.sig.output) {
        quote! {
            let __output = #call;
            let __output =
                __output.map_err(|__error| ::std::string::ToString::to_string(&__error))?;
            ::powerup_core::__private::to_value(__output)
        }
    } else {
        quote! {
            let __output = #call;
            ::powerup_core::__private::to_value(__output)
        }
    };

    let module_ident = format_ident!("__powerup_{}", function_ident);
    let invoke_ident = format_ident!("__invoke");
    let name_literal = LitStr::new(&powerup_name, function_ident.span());
    let description_literal = LitStr::new(&description, function_ident.span());
    let cfg_attributes = function
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("cfg"))
        .collect::<Vec<_>>();

    Ok(quote! {
        #function

        #(#cfg_attributes)*
        #[doc(hidden)]
        #[allow(non_snake_case)]
        mod #module_ident {
            #[doc(hidden)]
            pub fn #invoke_ident(
                __args: ::powerup_core::__private::Args,
            ) -> ::std::pin::Pin<::std::boxed::Box<
                dyn ::std::future::Future<
                    Output = ::std::result::Result<
                        ::powerup_core::__private::Json,
                        ::std::string::String,
                    >,
                > + ::std::marker::Send,
            >> {
                ::std::boxed::Box::pin(async move {
                    #(#bind_arguments)*
                    #body
                })
            }
        }

        #(#cfg_attributes)*
        ::powerup_core::__private::inventory::submit! {
            ::powerup_core::__private::RegisteredPowerup {
                name: #name_literal,
                description: #description_literal,
                parameters: &[#(#parameter_name_literals),*],
                invoke: #module_ident::#invoke_ident,
            }
        }
    })
}

fn parse_options(attr: TokenStream2) -> syn::Result<Options> {
    let mut options = Options::default();
    if attr.is_empty() {
        return Ok(options);
    }

    let metas = Punctuated::<Meta, Token![,]>::parse_terminated.parse2(attr)?;
    for meta in metas {
        match meta {
            Meta::NameValue(MetaNameValue { path, value, .. }) if path.is_ident("name") => {
                options.name = Some(string_value(value)?);
            }
            Meta::NameValue(MetaNameValue { path, value, .. }) if path.is_ident("description") => {
                options.description = Some(string_value(value)?);
            }
            other => {
                return Err(syn::Error::new_spanned(
                    other,
                    "unsupported #[powerup] option; use `name = \"...\"` or `description = \"...\"`",
                ));
            }
        }
    }

    Ok(options)
}

fn string_value(value: Expr) -> syn::Result<String> {
    match value {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Ok(text.value()),
        other => Err(syn::Error::new_spanned(
            other,
            "expected a string literal, for example name = \"my-powerup\"",
        )),
    }
}

fn doc_description(attributes: &[syn::Attribute]) -> String {
    let mut lines = Vec::new();
    for attribute in attributes {
        if !attribute.path().is_ident("doc") {
            continue;
        }
        if let Meta::NameValue(MetaNameValue {
            value:
                Expr::Lit(ExprLit {
                    lit: Lit::Str(text),
                    ..
                }),
            ..
        }) = &attribute.meta
        {
            let line = text.value().trim().to_owned();
            if !line.is_empty() {
                lines.push(line);
            }
        }
    }
    lines.join(" ")
}

fn reject_unsupported(function: &ItemFn) -> syn::Result<()> {
    if !function.sig.generics.params.is_empty() || function.sig.generics.where_clause.is_some() {
        return Err(syn::Error::new_spanned(
            &function.sig.generics,
            "powerup functions cannot be generic; move generic helpers behind the powerup",
        ));
    }
    if let Some(unsafety) = function.sig.unsafety {
        return Err(syn::Error::new_spanned(
            unsafety,
            "powerup functions cannot be unsafe",
        ));
    }
    Ok(())
}

fn returns_result(output: &ReturnType) -> bool {
    let ReturnType::Type(_, ty) = output else {
        return false;
    };
    let Type::Path(path) = &**ty else {
        return false;
    };
    path.path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "Result")
}

fn validate_name(name: &str, span: proc_macro2::Span) -> syn::Result<()> {
    let valid = !name.is_empty()
        && name.len() <= 64
        && name
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--");

    if valid {
        Ok(())
    } else {
        Err(syn::Error::new(
            span,
            format!(
                "derived powerup name `{name}` is invalid; rename the function or add #[powerup(name = \"my-powerup\")]"
            ),
        ))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn function(code: &str) -> ItemFn {
        syn::parse_str(code).unwrap()
    }

    fn expand_str(attr: &str, code: &str) -> syn::Result<TokenStream2> {
        let attr: TokenStream2 = attr.parse().unwrap();
        expand(attr, &function(code))
    }

    fn error(attr: &str, code: &str) -> String {
        expand_str(attr, code).unwrap_err().to_string()
    }

    #[test]
    fn derives_kebab_names_and_joined_doc_comments() {
        let tokens = expand_str(
            "",
            "/// Searches documents.\n///\n/// In bytes.\nfn search_docs() -> usize { 0 }",
        )
        .unwrap()
        .to_string();
        assert!(tokens.contains("\"search-docs\""), "{tokens}");
        assert!(
            tokens.contains("\"Searches documents. In bytes.\""),
            "{tokens}"
        );
        assert!(tokens.contains("inventory"), "{tokens}");
    }

    #[test]
    fn options_override_name_and_description() {
        let tokens = expand_str(
            "name = \"custom-powerup\", description = \"Custom docs\"",
            "fn anything() -> &'static str { \"ok\" }",
        )
        .unwrap()
        .to_string();
        assert!(tokens.contains("\"custom-powerup\""), "{tokens}");
        assert!(tokens.contains("\"Custom docs\""), "{tokens}");
    }

    #[test]
    fn rejects_unsupported_shapes_with_clear_messages() {
        assert!(error("", "fn generic<T>(value: T) {}").contains("cannot be generic"));
        assert!(error("", "fn receiver(&self) {}").contains("cannot take `self`"));
        assert!(error("", "fn by_ref(value: &str) {}").contains("owned values"));
        assert!(error("", "fn tuple((a, b): (i64, i64)) {}").contains("simple names"));
        assert!(error("", "unsafe fn unsafety() {}").contains("cannot be unsafe"));
    }

    #[test]
    fn rejects_bad_names_and_options() {
        assert!(error("name = \"Bad Name\"", "fn thing() {}").contains("invalid"));
        assert!(error("unknown = \"value\"", "fn thing() {}").contains("unsupported"));
        assert!(error("name = 42", "fn thing() {}").contains("string literal"));
        assert!(error("", "fn _hidden() {}").contains("invalid"));
    }

    #[test]
    fn keeps_cfg_attributes_on_generated_items() {
        let tokens = expand_str("", "#[cfg(unix)]\nfn unix_only() {}")
            .unwrap()
            .to_string();
        assert_eq!(tokens.matches("cfg").count(), 3, "{tokens}");
    }

    #[test]
    fn accepts_async_and_result_functions() {
        assert!(
            expand_str(
                "",
                "async fn work(value: String) -> Result<String, String> { Ok(value) }"
            )
            .is_ok()
        );
        assert!(expand_str("", "fn unit() -> () { () }").is_ok());
    }
}
