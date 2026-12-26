//! Derive macros for building Zest widget inspectors.
use proc_macro::TokenStream;
use proc_macro_crate::{FoundCrate, crate_name};
use quote::{format_ident, quote};
use syn::{Data, DeriveInput, parse_macro_input, parse_quote};

/// Derive `Inspect` for a struct, visiting fields in declaration order.
/// Named fields use their identifiers and tuple fields their indices as stable keys.
/// Use `#[inspect(name = "Volume")]` to change the label or `#[inspect(skip)]` to
/// omit a field and its trait bound.
#[proc_macro_derive(Inspect, attributes(inspect))]
pub fn inspect(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expand(input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

// proc-macro-crate normalizes both "zest-ui" and "zest_ui" to "zest_ui".
// Cargo uses our lib name "zest" for the first and an explicit alias for the second.
fn uses_underscore_alias(manifest: &str) -> bool {
    fn has_alias(scope: &toml_edit::Item) -> bool {
        ["dependencies", "dev-dependencies", "build-dependencies"]
            .into_iter()
            .filter_map(|section| scope.get(section)?.get("zest_ui"))
            .any(|dep| {
                dep.get("package").and_then(|v| v.as_str()) == Some("zest-ui")
                    || dep.get("workspace").and_then(|v| v.as_bool()) == Some(true)
            })
    }

    let Ok(doc) = toml_edit::Document::parse(manifest) else {
        return false;
    };
    has_alias(doc.as_item())
        || doc
            .get("target")
            .and_then(|v| v.as_table())
            .is_some_and(|targets| targets.iter().any(|(_, scope)| has_alias(scope)))
}

fn published_lib_name() -> &'static str {
    let aliased = std::env::var_os("CARGO_MANIFEST_DIR")
        .and_then(|dir| std::fs::read_to_string(std::path::Path::new(&dir).join("Cargo.toml")).ok())
        .is_some_and(|s| uses_underscore_alias(&s));
    if aliased { "zest_ui" } else { "zest" }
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
            // The published package is zest-ui, but its library target is
            // named zest. Respect dependency aliases in the consuming crate.
            let n = match crate_name("zest-ui").or_else(|_| crate_name("zest")) {
                Ok(FoundCrate::Name(n)) if n == "zest_ui" => {
                    format_ident!("{}", published_lib_name())
                }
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

#[cfg(test)]
mod tests {
    use super::uses_underscore_alias;

    #[test]
    fn published_crate_and_explicit_alias_have_different_imports() {
        assert!(!uses_underscore_alias("[dependencies]\nzest-ui = '0.2'"));
        assert!(uses_underscore_alias(
            "[dependencies]\nzest_ui = { package = 'zest-ui', version = '0.2' }"
        ));
        assert!(uses_underscore_alias(
            "[dev-dependencies]\nzest_ui.workspace = true"
        ));
        assert!(uses_underscore_alias(
            "[target.'cfg(windows)'.dependencies.zest_ui]\npackage = 'zest-ui'"
        ));
    }
}
