use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{parse_macro_input, Data, DeriveInput, Ident, Token, Type};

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

/// Derive macro that generates a Godot constants class from an enum.
///
/// Given:
/// ```ignore
/// #[derive(GodotConstants)]
/// #[godot(via = i32)]
/// pub enum PlayerState {
///     Idle = 0,
///     Run = 1,
/// }
/// ```
///
/// Generates:
/// ```ignore
/// #[derive(GodotClass)]
/// #[class(init, base = Object)]
/// pub struct PlayerStateConstants;
///
/// #[godot_api]
/// impl PlayerStateConstants {
///     #[constant]
///     pub const IDLE: i32 = PlayerState::Idle as i32;
///     #[constant]
///     pub const RUN: i32 = PlayerState::Run as i32;
/// }
/// ```
#[proc_macro_derive(GodotConstants, attributes(godot))]
pub fn derive_godot_constants(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let enum_name = &input.ident;
    let vis = &input.vis;
    let struct_name = format_ident!("{}Enum", enum_name);

    // Parse #[godot(via = Type)], default to i32
    let via_type: Type = parse_godot_via(&input.attrs).unwrap_or_else(|| syn::parse_quote!(i32));

    // Collect enum variants
    let variants = match &input.data {
        Data::Enum(data) => &data.variants,
        _ => panic!("GodotConstants can only be derived for enums"),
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
