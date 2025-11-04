use proc_macro::TokenStream;
use syn::{ItemTrait, parse_macro_input};

mod generics_unbracketed;
mod implement;

#[proc_macro_attribute]
pub fn impl_trait_alias(_attr: TokenStream, origin: TokenStream) -> TokenStream {
    let item_trait: ItemTrait = {
        let input = origin.clone();
        parse_macro_input!(input)
    };

    let generated = match implement::code_gen(item_trait) {
        Ok(t) => t,
        Err(e) => e.into_compile_error(),
    }
    .into();

    TokenStream::from_iter([origin, generated])
}
