use proc_macro::TokenStream;
use quote::quote;
use syn::Data;
use syn::Fields;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(Params)]
pub fn derive_params(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let name = ast.ident;
    let name_str = name.to_string();
    let mut args = Vec::new();

    match ast.data {
        Data::Struct(s) => match s.fields {
            Fields::Named(named) => {
                for field in named.named.iter() {
                    let name_string = field.ident.as_ref().unwrap().to_string();
                    args.push(quote! { .arg(::clap_lite::Arg::new(#name_string))});
                }
            }
            _ => {
                return syn::Error::new_spanned(
                    &name,
                    "Params only supports structs with named fields",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(
                &name,
                "Params only supports structs with named fields",
            )
            .to_compile_error()
            .into();
        }
    }

    let expanded = quote! {
        impl #name {
            pub fn command() -> ::clap_lite::Command {
                ::clap_lite::Command::new(#name_str) #( #args )*
            }
        }

    };
    expanded.into()
}

#[proc_macro_derive(Hello)]
pub fn derive_hello(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let name = ast.ident;
    let name_str = name.to_string();

    let expanded = quote! {
        impl #name {
            pub fn hello() -> &'static str {
                #name_str
            }

        }
    };
    expanded.into()
}

#[proc_macro_derive(FieldNames)]
pub fn derive_field_names(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    let name = ast.ident;
    let mut field_names: Vec<String> = Vec::new();
    match ast.data {
        Data::Struct(s) => match s.fields {
            Fields::Named(named) => {
                for field in named.named.iter() {
                    let name_string = field.ident.as_ref().unwrap().to_string();
                    field_names.push(name_string);
                }
            }
            _ => {
                return syn::Error::new_spanned(
                    &name,
                    "FieldNames only supports structs with named fields",
                )
                .to_compile_error()
                .into();
            }
        },
        _ => {
            return syn::Error::new_spanned(
                &name,
                "FieldNames only supports structs with named fields",
            )
            .to_compile_error()
            .into();
        }
    }
    let expanded = quote! {
        impl #name {
            pub fn field_names() -> &'static [&'static str] {
                &[ #( #field_names ),*]
            }
        }
    };
    expanded.into()
}

//macro_rules! define_error_kinds {
//    ($($name:ident($ty:ty)),* $(,)?) => {
//        #[non_exhaustive]
//        pub enum ErrorKind {
//            $( $name($ty), )*
//        }
//
//        impl Error {
//            pub fn get_details(&self) -> String {
//                match &self.kind {
//                    $( ErrorKind::$name(txt) => txt.to_string(), )*
//                }
//            }
//        }
//    };
//}
