//! Procedural macros for oxidized
//!
//! Provides derive macros for common patterns in the oxidized ECS architecture.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, DeriveInput, Data, Fields, Attribute, Expr, Lit};

/// Derive the `AdjointType` trait for newtype wrappers.
///
/// This macro automatically implements bidirectional conversion between
/// ECS wrapper types and their core counterparts.
///
/// # Requirements
///
/// - The type must be a newtype struct (single unnamed field)
/// - The inner type must implement `Clone`
///
/// # Basic Usage
///
/// ```ignore
/// use oxidized_macros::AdjointType;
///
/// // The wrapper type (in oxidized crate)
/// #[derive(Component, AdjointType)]
/// pub struct Brush(pub oxidized_core::Brush);
///
/// // Generates:
/// // impl oxidized::AdjointType for oxidized_core::Brush {
/// //     type EcsWrapper = Brush;
/// //     fn from_ecs(wrapper: &Brush) -> Self { wrapper.0.clone() }
/// //     fn to_ecs(self) -> Brush { Brush(self) }
/// // }
/// ```
///
/// # Custom Extraction
///
/// For types that need custom conversion logic (not just `.0.clone()`),
/// use the `#[adjoint(extract = "method_name")]` attribute:
///
/// ```ignore
/// #[derive(Component, AdjointType)]
/// #[adjoint(extract = "to_core_buffer", lift = "from_core")]
/// pub struct ImageBuffer { ... }
///
/// // Generates:
/// // fn from_ecs(wrapper: &ImageBuffer) -> Self { wrapper.to_core_buffer() }
/// // fn to_ecs(self) -> ImageBuffer { ImageBuffer::from_core(self) }
/// ```
#[proc_macro_derive(AdjointType, attributes(adjoint))]
pub fn derive_adjoint_type(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let wrapper_name = &input.ident;

    // Parse attributes for custom extraction/lifting
    let (extract_method, lift_method) = parse_adjoint_attrs(&input.attrs);

    // Get the inner type from the newtype
    let inner_type = match &input.data {
        Data::Struct(data) => {
            match &data.fields {
                Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                    fields.unnamed.first().unwrap().ty.clone()
                }
                Fields::Named(fields) if fields.named.len() == 1 => {
                    // Also support single named field structs
                    fields.named.first().unwrap().ty.clone()
                }
                _ => {
                    return syn::Error::new_spanned(
                        &input.ident,
                        "AdjointType can only be derived for newtype structs (single field)"
                    ).to_compile_error().into();
                }
            }
        }
        _ => {
            return syn::Error::new_spanned(
                &input.ident,
                "AdjointType can only be derived for structs"
            ).to_compile_error().into();
        }
    };

    // Generate the from_ecs implementation
    let from_ecs_impl = match &extract_method {
        Some(method) => {
            let method_ident = syn::Ident::new(method, proc_macro2::Span::call_site());
            quote! { wrapper.#method_ident() }
        }
        None => quote! { wrapper.0.clone() }
    };

    // Generate the to_ecs implementation
    let to_ecs_impl = match &lift_method {
        Some(method) => {
            let method_ident = syn::Ident::new(method, proc_macro2::Span::call_site());
            quote! { #wrapper_name::#method_ident(self) }
        }
        None => quote! { #wrapper_name(self) }
    };

    // The AdjointType trait is in crate::adjoint within the oxidized crate
    // Since this macro is used within oxidized, we use crate::adjoint::AdjointType
    let expanded = quote! {
        impl crate::adjoint::AdjointType for #inner_type {
            type EcsWrapper = #wrapper_name;

            fn from_ecs(wrapper: &Self::EcsWrapper) -> Self {
                #from_ecs_impl
            }

            fn to_ecs(self) -> Self::EcsWrapper {
                #to_ecs_impl
            }
        }
    };

    TokenStream::from(expanded)
}

/// Parse the #[adjoint(...)] attributes
fn parse_adjoint_attrs(attrs: &[Attribute]) -> (Option<String>, Option<String>) {
    let mut extract = None;
    let mut lift = None;

    for attr in attrs {
        if !attr.path().is_ident("adjoint") {
            continue;
        }

        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("extract") {
                let value: Expr = meta.value()?.parse()?;
                if let Expr::Lit(expr_lit) = value {
                    if let Lit::Str(lit_str) = expr_lit.lit {
                        extract = Some(lit_str.value());
                    }
                }
            } else if meta.path.is_ident("lift") {
                let value: Expr = meta.value()?.parse()?;
                if let Expr::Lit(expr_lit) = value {
                    if let Lit::Str(lit_str) = expr_lit.lit {
                        lift = Some(lit_str.value());
                    }
                }
            }
            Ok(())
        });
    }

    (extract, lift)
}

/// Derive macro for ECS wrapper types that implement Deref to their inner type.
///
/// This is a convenience macro that generates both the newtype struct and
/// the necessary Deref/DerefMut implementations.
///
/// # Usage
///
/// ```ignore
/// // Instead of writing:
/// #[derive(Component)]
/// pub struct Brush(pub oxidized_core::Brush);
/// impl Deref for Brush { ... }
/// impl DerefMut for Brush { ... }
///
/// // You can use:
/// ecs_wrapper!(Brush wraps oxidized_core::Brush as Component);
/// ```
#[proc_macro]
pub fn ecs_wrapper(input: TokenStream) -> TokenStream {
    // Parse: Name wraps InnerType as DeriveTrait1, DeriveTrait2
    let input_str = input.to_string();
    let parts: Vec<&str> = input_str.split_whitespace().collect();

    if parts.len() < 4 || parts[1] != "wraps" {
        return syn::Error::new(
            proc_macro2::Span::call_site(),
            "Expected: Name wraps InnerType as Trait1, Trait2, ..."
        ).to_compile_error().into();
    }

    let wrapper_name: proc_macro2::TokenStream = parts[0].parse().unwrap();

    // Find "as" position
    let as_pos = parts.iter().position(|&s| s == "as").unwrap_or(parts.len());
    let inner_type_str = parts[2..as_pos].join(" ");
    let inner_type: proc_macro2::TokenStream = inner_type_str.parse().unwrap();

    // Parse traits after "as"
    let traits_str = if as_pos < parts.len() - 1 {
        parts[as_pos + 1..].join(" ").replace(",", "")
    } else {
        String::new()
    };

    let derives = if !traits_str.is_empty() {
        let traits: proc_macro2::TokenStream = traits_str.parse().unwrap();
        quote! { #[derive(#traits)] }
    } else {
        quote! {}
    };

    let expanded = quote! {
        #derives
        pub struct #wrapper_name(pub #inner_type);

        impl std::ops::Deref for #wrapper_name {
            type Target = #inner_type;

            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl std::ops::DerefMut for #wrapper_name {
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }
    };

    TokenStream::from(expanded)
}
