use std::collections::HashMap;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{
    Error, Ident, ItemTrait, Path, PathArguments, PathSegment, QSelf, Result, Token, TraitItem,
    TraitItemType, Type, TypePath, WherePredicate, parse_quote,
    punctuated::{self},
    spanned::Spanned,
    visit_mut::VisitMut,
};

use crate::generics_unbracketed::split_for_impl_unbracketed;

pub(crate) fn code_gen(item_trait: ItemTrait) -> Result<TokenStream> {
    let ItemTrait {
        unsafety,
        restriction: _,
        ident,
        mut generics,
        mut supertraits,
        items,
        ..
    } = item_trait;

    let mut assoc_types: Vec<AssociatedTypeInfo> = Vec::new();
    for item in items.iter() {
        if let TraitItem::Type(ty) = item
            && ty.default.is_none()
        {
            assoc_types.push(handle_trait_type(ty)?);
        }
    }

    {
        let mut replacer = ReplaceTypeVisitor::new(&ident, &assoc_types);

        if !supertraits.is_empty() {
            supertraits
                .iter_mut()
                .for_each(|bound| replacer.visit_type_param_bound_mut(bound));
        }

        replacer.visit_generics_mut(&mut generics);

        if let Some(where_clause) = &mut generics.where_clause {
            replacer.visit_where_clause_mut(where_clause);
        }

        for assoc_type in assoc_types.iter_mut() {
            for predicate in assoc_type.extra_predicates.iter_mut() {
                replacer.visit_where_predicate_mut(predicate);
            }
        }
    }

    let insert_generics = assoc_types.iter().map(|i| &i.bind_generic);
    let type_assign = assoc_types.iter().map(
        |AssociatedTypeInfo {
             ident,
             bind_generic,
             ..
         }| {
            quote! {type #ident = #bind_generic;}
        },
    );

    let assoc_type_bounds = assoc_types
        .iter()
        .map(|i| i.extra_predicates.iter())
        .flatten();

    let (impl_g, type_g, where_bounds) = split_for_impl_unbracketed(&generics);
    let self_generic = temp_generic(&<Token![Self]>::default().into());

    Ok(quote! {
        #unsafety impl<
            #impl_g
            #[allow(non_camel_case_types)] #self_generic,
            #(#[allow(non_camel_case_types)] #insert_generics,)*
        > #ident<#type_g> for #self_generic
        where
            Self: #supertraits,
            #(#assoc_type_bounds,)*
            #where_bounds
        {
            #(#type_assign)*
        }
    })
}

struct AssociatedTypeInfo<'a> {
    ident: &'a Ident,
    bind_generic: Ident,
    extra_predicates: Vec<WherePredicate>,
}

fn handle_trait_type(trait_item_type: &TraitItemType) -> Result<AssociatedTypeInfo<'_>> {
    let TraitItemType {
        ident,
        generics,
        bounds,
        ..
    } = trait_item_type;

    if !generics.params.is_empty() {
        return Err(Error::new(
            generics.span(),
            "associate type must have no generic params",
        ));
    }

    let bind_generic = temp_generic(ident);

    let mut extra_predicates: Vec<WherePredicate> = Vec::new();
    if !bounds.is_empty() {
        extra_predicates.push(parse_quote! {
            #bind_generic: #bounds
        });
    }

    if let Some(where_clause) = &generics.where_clause {
        extra_predicates.extend(where_clause.predicates.iter().cloned());
    }

    Ok(AssociatedTypeInfo {
        ident,
        extra_predicates,
        bind_generic,
    })
}

fn temp_generic(ident: &Ident) -> Ident {
    format_ident!("__ImplTraitAlias_{ident}", span = ident.span())
}

// Visitor =========

struct ReplaceTypeVisitor<'a> {
    type_map: HashMap<Ident, Ident>,
    trait_ident: &'a Ident,
}

impl<'a> ReplaceTypeVisitor<'a> {
    pub fn new(trait_ident: &'a Ident, assoc_types: &[AssociatedTypeInfo]) -> Self {
        Self {
            trait_ident,
            type_map: HashMap::from_iter(
                assoc_types
                    .iter()
                    .map(|info| (info.ident.clone(), info.bind_generic.clone())),
            ),
        }
    }

    fn try_replace(&self, i: &mut syn::TypePath) -> bool {
        let mut seg_iter = match &i.path {
            Path {
                leading_colon: None,
                segments,
            } => segments.iter(),
            _ => return false,
        };

        match &i.qself {
            // <Self as Trait<...>>::
            Some(QSelf { ty, position, .. }) => {
                if !type_is_self(&ty) {
                    return false;
                }
                match *position {
                    0 => {}
                    1 if expect_segment(&mut seg_iter, self.trait_ident) => {}
                    _ => return false,
                }
            }
            None => {
                if !expect_segment(&mut seg_iter, &"Self") {
                    return false;
                }
            }
        }

        let (
            Some(PathSegment {
                ident: seg2,
                arguments: PathArguments::None,
            }),
            None,
        ) = ({ (seg_iter.next(), seg_iter.next()) })
        else {
            return false;
        };

        let Some(replacement) = self.type_map.get(seg2) else {
            return false;
        };

        *i = parse_quote!(#replacement);
        true
    }
}

fn expect_segment<T>(iter: &mut punctuated::Iter<'_, PathSegment>, expect: &T) -> bool
where
    Ident: PartialEq<T>,
{
    match iter.next() {
        Some(seg) => seg.ident == *expect,
        None => false,
    }
}

fn type_is_self(ty: &Type) -> bool {
    matches!(ty, Type::Path(TypePath { qself: None, path }) if path.is_ident("Self"))
}

impl VisitMut for ReplaceTypeVisitor<'_> {
    fn visit_type_path_mut(&mut self, i: &mut syn::TypePath) {
        if !self.try_replace(i) {
            syn::visit_mut::visit_type_path_mut(self, i);
        }
    }
}
