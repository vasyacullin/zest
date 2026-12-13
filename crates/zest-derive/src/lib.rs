use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, parse_macro_input, parse_quote};

#[proc_macro_derive(Inspect, attributes(inspect))]
pub fn inspect(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = input.ident;
    let Data::Struct(data) = input.data else {
        return Err(syn::Error::new_spanned(name, "Inspect requires a struct"));
    };
    let path = match crate_name("zest-widgets") {
        Ok(FoundCrate::Name(n)) => {
            let n = format_ident!("{}", n);
            quote!(::#n)
        }
        Ok(FoundCrate::Itself) => quote!(::zest_widgets),
        Err(_) => {
            let n = match crate_name("zest") {
                Ok(FoundCrate::Name(n)) => format_ident!("{}", n),
                _ => format_ident!("zest"),
            };
            quote!(::#n::widgets)
        }
    };
    let mut generics = input.generics;
    let mut rows = Vec::new();
    for (i, field) in data.fields.into_iter().enumerate() {
        let mut skip = false;
        let key = field
            .ident
            .as_ref()
            .map_or_else(|| i.to_string(), ToString::to_string);
        let mut label = key.clone();
        for attr in field.attrs.iter().filter(|a| a.path().is_ident("inspect")) {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("skip") {
                    skip = true;
                } else if meta.path.is_ident("name") {
                    label = meta.value()?.parse::<syn::LitStr>()?.value();
                } else {
                    return Err(meta.error("expected skip or name"));
                }
                Ok(())
            })?;
        }
        if skip {
            continue;
        }
        let member = field
            .ident
            .map(syn::Member::Named)
            .unwrap_or_else(|| syn::Member::Unnamed(i.into()));
        let ty = field.ty;
        generics
            .make_where_clause()
            .predicates
            .push(parse_quote!(#ty:#path::Inspect));
        rows.push(quote! {
            changed |= ui.push_id(#key, |ui| {
                #path::Inspect::inspect_field(&mut self.#member, ui, #label)
            });
        });
    }
    let (imp, ty, w) = generics.split_for_impl();
    Ok(quote! {
        impl #imp #path::Inspect for #name #ty #w {
            fn inspect_field(&mut self, ui: &mut #path::Ui<'_>, label: &str) -> bool {
                if !label.is_empty() {
                    ui.heading(label);
                }
                let mut changed = false;
                #(#rows)*
                changed
            }
        }
    })
}
