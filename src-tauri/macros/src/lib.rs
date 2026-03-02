use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, Type};

#[proc_macro_derive(AutoFrom, attributes(from_type, required))]
pub fn auto_from(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let dst_name = &input.ident;

    // Extract source type from #[from_type(SourceType)]
    let from_type = input.attrs.iter()
        .find(|attr| attr.path().is_ident("from_type"))
        .and_then(|attr| attr.parse_args::<Type>().ok())
        .expect("Must specify #[from_type(SourceType)]");

    let Data::Struct(data_struct) = &input.data else {
        panic!("AutoFrom only works on structs");
    };

    let Fields::Named(fields) = &data_struct.fields else {
        panic!("AutoFrom only works on structs with named fields");
    };

    // Separate required vs copied fields
    let mut required_fields = Vec::new();
    let mut copied_fields = Vec::new();

    for field in &fields.named {
        let field_name = field.ident.as_ref().unwrap();
        let is_required = field.attrs.iter()
            .any(|attr| attr.path().is_ident("required"));

        if is_required {
            required_fields.push(field_name);
        } else {
            copied_fields.push(field_name);
        }
    }

    let required_types: Vec<_> = fields.named.iter()
        .filter(|f| {
            f.attrs.iter().any(|attr| attr.path().is_ident("required"))
        })
        .map(|f| &f.ty)
        .collect();

    let expanded = quote! {
        impl #dst_name {
            pub fn from_some(src: #from_type, #(#required_fields: #required_types),*) -> Self {
                Self {
                    #(
                        #copied_fields: src.#copied_fields,
                    )*
                    #(
                        #required_fields,
                    )*
                }
            }
        }
    };

    TokenStream::from(expanded)
}