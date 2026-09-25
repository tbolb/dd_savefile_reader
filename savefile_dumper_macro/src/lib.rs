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

// Add `bound` to every type parameter.
fn add_trait_bounds(mut generics: Generics, bound: &syn::Path) -> Generics {
    for param in &mut generics.params {
        if let GenericParam::Type(type_param) = param {
            type_param.bounds.push(parse_quote!(#bound));
        }
    }
    generics
}

#[proc_macro_derive(SaveFileDeserialize)]
pub fn derive_save_file_deserialize(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = input.ident;

    let generics = add_trait_bounds(input.generics, &parse_quote!(SaveFileDeserialize));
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

fn serialize_fields(data: &Data) -> TokenStream {
    match *data {
        Data::Struct(ref data) => match data.fields {
            Fields::Named(ref fields) => {
                let recurse = fields.named.iter().map(|f| {
                    let name = &f.ident;
                    let ty = &f.ty;
                    quote_spanned! { f.span() =>
                        <#ty as SaveFileSerialize>::serialize(&self.#name, w)?;
                    }
                });
                quote! {
                     #(#recurse)*
                }
            }
            Fields::Unnamed(ref fields) => {
                let recurse = fields.unnamed.iter().enumerate().map(|(i, f)| {
                    let ty = &f.ty;
                    let index = syn::Index::from(i);

                    quote_spanned! { f.span() =>
                        <#ty as SaveFileSerialize>::serialize(&self.#index, w)?;
                    }
                });

                quote! {
                     #(#recurse)*
                }
            }
            Fields::Unit => {
                unimplemented!()
            }
        },
        Data::Enum(_) | Data::Union(_) => unimplemented!(),
    }
}

#[proc_macro_derive(SaveFileSerialize)]
pub fn derive_save_file_serialize(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = input.ident;

    let generics = add_trait_bounds(input.generics, &parse_quote!(SaveFileSerialize));
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let fields = serialize_fields(&input.data);

    let expanded = quote! {
        impl #impl_generics SaveFileSerialize for #name #ty_generics #where_clause {
            fn serialize<W: Write>(&self, w: &mut W) -> Result<()> {
                #fields
                Ok(())
            }
        }
    };

    proc_macro::TokenStream::from(expanded)
}

/// Generates `crate::SaveFileVisit` for a struct with named fields, exposing
/// each field under its Rust name.
#[proc_macro_derive(SaveFileVisit)]
pub fn derive_save_file_visit(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let name = input.ident;
    let generics = add_trait_bounds(input.generics, &parse_quote!(crate::SaveFileVisit));
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let fields = match input.data {
        Data::Struct(syn::DataStruct {
            fields: Fields::Named(fields),
            ..
        }) => fields.named,
        _ => {
            return syn::Error::new(
                name.span(),
                "SaveFileVisit supports only structs with named fields",
            )
            .to_compile_error()
            .into();
        }
    };
    let idents: Vec<_> = fields.iter().map(|f| f.ident.clone().unwrap()).collect();
    let names: Vec<_> = idents.iter().map(|i| i.to_string()).collect();

    let expanded = quote! {
        impl #impl_generics crate::SaveFileVisit for #name #ty_generics #where_clause {
            fn kind(&self) -> crate::FieldKind {
                crate::FieldKind::Struct
            }

            fn child(&self, segment: crate::PathSegment<'_>) -> Option<&dyn crate::SaveFileVisit> {
                match segment {
                    #(crate::PathSegment::Field(#names) => Some(&self.#idents),)*
                    _ => None,
                }
            }

            fn child_mut(
                &mut self,
                segment: crate::PathSegment<'_>,
            ) -> Option<&mut dyn crate::SaveFileVisit> {
                match segment {
                    #(crate::PathSegment::Field(#names) => Some(&mut self.#idents),)*
                    _ => None,
                }
            }

            fn children(&self) -> Vec<(crate::PathSegment<'static>, &dyn crate::SaveFileVisit)> {
                vec![#((crate::PathSegment::Field(#names), &self.#idents as &dyn crate::SaveFileVisit),)*]
            }
        }
    };

    proc_macro::TokenStream::from(expanded)
}
