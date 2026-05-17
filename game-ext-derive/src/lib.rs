use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Data, DeriveInput, Ident, Token, Type, Lit, MetaNameValue};

/// Parse `#[proxy(name = "CustomName")]` attribute to extract the custom name.
fn parse_proxy_name(attrs: &[syn::Attribute]) -> Option<String> {
    for attr in attrs {
        if attr.path().is_ident("proxy") {
            let result = attr.parse_args_with(|input: &syn::parse::ParseBuffer| {
                let nv: MetaNameValue = input.parse()?;
                if nv.path.is_ident("name") {
                    if let syn::Expr::Lit(syn::ExprLit { lit: Lit::Str(s), .. }) = &nv.value {
                        Ok(s.value())
                    } else {
                        Err(syn::Error::new_spanned(&nv.value, "expected a string literal"))
                    }
                } else {
                    Err(syn::Error::new_spanned(&nv.path, "expected `name`"))
                }
            });
            if let Ok(name) = result {
                return Some(name);
            }
        }
    }
    None
}

/// Convert CamelCase to SCREAMING_SNAKE_CASE.
/// e.g. "Idle" -> "IDLE", "JumpAttack" -> "JUMP_ATTACK"
fn to_screaming_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(c.to_ascii_uppercase());
    }
    result
}

/// Parse `#[godot(via = TypeName)]` attribute to extract the type.
fn parse_godot_via(attrs: &[syn::Attribute]) -> Option<Type> {
    for attr in attrs {
        if attr.path().is_ident("godot") {
            let result = attr.parse_args_with(|input: &syn::parse::ParseBuffer| {
                let _: Ident = input.parse()?;
                let _: Token![=] = input.parse()?;
                let ty: Type = input.parse()?;
                Ok(ty)
            });
            if let Ok(ty) = result {
                return Some(ty);
            }
        }
    }
    None
}

/// Attribute macro that generates a Godot constants class from an enum,
/// and automatically adds common derives.
///
/// Given:
/// ```ignore
/// #[godot_constants]
/// #[godot(via = i32)]
/// pub enum PlayerState {
///     Idle = 0,
///     Run = 1,
/// }
/// ```
///
/// Expands to:
/// ```ignore
/// #[derive(GodotConvert, Var, Export, Default, Clone, Copy, Debug, PartialEq, Eq, Hash)]
/// #[godot(via = i32)]
/// pub enum PlayerState {
///     Idle = 0,
///     Run = 1,
/// }
///
/// #[derive(GodotClass)]
/// #[class(init, base = Object)]
/// pub struct PlayerStateEnum;
///
/// #[godot_api]
/// impl PlayerStateEnum {
///     #[constant]
///     pub const IDLE: i32 = PlayerState::Idle as i32;
///     #[constant]
///     pub const RUN: i32 = PlayerState::Run as i32;
/// }
/// ```
/// Derive macro for the `Proxy` trait.
///
/// Automatically generates `fn name() -> &'static str` and `fn proxy_name(&self) -> &str`
/// using the struct's type name.
///
/// By default, the proxy name is the struct's identifier (e.g. `GameProxy` → `"GameProxy"`).
/// You can customize the name with `#[proxy(name = "CustomName")]`.
///
/// # Example
///
/// ```ignore
/// #[derive(Proxy)]
/// struct GameProxy {
///     score: i32,
/// }
/// // Generates:
/// // impl Proxy for GameProxy {
/// //     fn name() -> &'static str { "GameProxy" }
/// //     fn proxy_name(&self) -> &str { "GameProxy" }
/// // }
///
/// #[derive(Proxy)]
/// #[proxy(name = "MyCustomProxy")]
/// struct OtherProxy {}
/// // Generates:
/// // impl Proxy for OtherProxy {
/// //     fn name() -> &'static str { "MyCustomProxy" }
/// //     fn proxy_name(&self) -> &str { "MyCustomProxy" }
/// // }
/// ```
#[proc_macro_derive(Proxy, attributes(proxy))]
pub fn derive_proxy(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let struct_name = &input.ident;

    let name_str = parse_proxy_name(&input.attrs)
        .unwrap_or_else(|| struct_name.to_string());

    let expanded = quote! {
        impl ::game_ext::pure_mvc::Proxy for #struct_name {
            fn name() -> &'static str { #name_str }
            fn proxy_name(&self) -> &str { #name_str }
        }
    };

    TokenStream::from(expanded)
}

/// Derive macro that generates string conversion for enums, returning `"EnumName::VariantName"`.
///
/// Generates:
/// - `to_enum_string(&self) -> &'static str` — zero-allocation, returns static string
/// - `impl Display` — enables `.to_string()` → `String` and `format!()` support
///
/// # Example
///
/// ```ignore
/// #[derive(Enum)]
/// enum A { B, C }
///
/// assert_eq!(A::B.to_enum_string(), "A::B");
/// assert_eq!(A::C.to_string(), "A::C");
/// ```
#[proc_macro_derive(Enum)]
pub fn derive_enum(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let enum_name = &input.ident;

    let variants = match &input.data {
        Data::Enum(data) => &data.variants,
        _ => panic!("Enum derive can only be applied to enums"),
    };

    let match_arms: Vec<_> = variants
        .iter()
        .map(|variant| {
            let variant_ident = &variant.ident;
            let full_str = format!("{}::{}", enum_name, variant_ident);
            match &variant.fields {
                syn::Fields::Named(fields) => {
                    let field_names: Vec<_> = fields.named.iter().map(|f| &f.ident).collect();
                    quote! { #enum_name::#variant_ident { #(#field_names),* } => #full_str }
                }
                syn::Fields::Unnamed(fields) => {
                    let field_names: Vec<_> = (0..fields.unnamed.len()).map(|i| format_ident!("_{i}")).collect();
                    quote! { #enum_name::#variant_ident(#(#field_names),*) => #full_str }
                }
                syn::Fields::Unit => {
                    quote! { #enum_name::#variant_ident => #full_str }
                }
            }
        })
        .collect();

    let expanded = quote! {
        impl #enum_name {
            /// Returns the string representation as `&'static str` in the form "EnumName::VariantName".
            pub fn to_enum_string(&self) -> &'static str {
                match self {
                    #(#match_arms),*
                }
            }
        }

        impl ::std::fmt::Display for #enum_name {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                f.write_str(self.to_enum_string())
            }
        }

        impl ::std::convert::From<#enum_name> for String {
            fn from(val: #enum_name) -> String {
                val.to_enum_string().to_owned()
            }
        }

        impl ::std::convert::From<#enum_name> for &'static str {
            fn from(val: #enum_name) -> &'static str {
                val.to_enum_string()
            }
        }
    };

    TokenStream::from(expanded)
}

#[proc_macro_attribute]
pub fn godot_constants(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input = parse_macro_input!(item as DeriveInput);

    let enum_name = &input.ident;
    let vis = &input.vis;
    let struct_name = format_ident!("{}Enum", enum_name);

    // Parse #[godot(via = Type)], default to i32
    let via_type: Type = parse_godot_via(&input.attrs).unwrap_or_else(|| syn::parse_quote!(i32));

    // Collect enum variants
    let variants = match &input.data {
        Data::Enum(data) => &data.variants,
        _ => panic!("godot_constants can only be applied to enums"),
    };

    // Generate constant definitions for each variant
    let const_defs: Vec<_> = variants
        .iter()
        .map(|variant| {
            let variant_ident = &variant.ident;
            let const_name =
                format_ident!("{}", to_screaming_snake_case(&variant_ident.to_string()));
            quote! {
                #[constant]
                pub const #const_name: #via_type = #enum_name::#variant_ident as #via_type;
            }
        })
        .collect();

    let expanded = quote! {
        #[derive(
            ::godot::prelude::GodotConvert,
            ::godot::prelude::Var,
            ::godot::prelude::Export,
            Default,
            Clone,
            Copy,
            Debug,
            PartialEq,
            Eq,
            Hash,
        )]
        #input

        #[derive(::godot::prelude::GodotClass)]
        #[class(init, base = Object)]
        #vis struct #struct_name;

        #[::godot::prelude::godot_api]
        impl #struct_name {
            #(#const_defs)*
        }
    };

    TokenStream::from(expanded)
}
