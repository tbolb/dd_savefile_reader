use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Fields, GenericParam, Generics, parse_macro_input, parse_quote};

fn deserialize_fields(data: &Data) -> TokenStream {
    match *data {
        Data::Struct(ref data) => match data.fields {
            Fields::Named(ref fields) => {
                let recurse = fields.named.iter().map(|f| {
                    let name = &f.ident;
                    let ty = &f.ty;
                    quote_spanned! { f.span() =>
                        #name: <#ty as SaveFileDeserialize>::deserialize(r)?
                    }
                });
                quote! {
                     #(#recurse,)*
                }
            }
            Fields::Unnamed(ref fields) => {
                let recurse = fields.unnamed.iter().map(|f| {
                    let ty = &f.ty;

                    quote_spanned! { f.span() =>
                        <#ty as SaveFileDeserialize>::deserialize(r)?
                    }
                });

                quote! {
                     #(#recurse,)*
                }
            }
            Fields::Unit => {
                unimplemented!()
            }
        },
        Data::Enum(_) | Data::Union(_) => unimplemented!(),
    }
}

// Add a bound `T: SaveFileDeserialize` to every type parameter T.
fn add_trait_bounds(mut generics: Generics) -> Generics {
    for param in &mut generics.params {
        if let GenericParam::Type(ref mut type_param) = *param {
            type_param.bounds.push(parse_quote!(SaveFileDeserialize));
        }
    }
    generics
}

#[proc_macro_derive(SaveFileDeserialize)]
pub fn derive_save_file_deserialize(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = input.ident;

    let generics = add_trait_bounds(input.generics);
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let fields = deserialize_fields(&input.data);

    let expanded = quote! {
        impl #impl_generics SaveFileDeserialize for #name #ty_generics #where_clause {
            fn deserialize<R: Read>(r: &mut R) -> Result<Self> {
                Ok(
                    Self {
                        #fields
                    }
                )
            }
        }
    };

    proc_macro::TokenStream::from(expanded)
}
