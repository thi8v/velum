use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Attribute, Expr, Ident, Result, Token, Type, Visibility,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

#[proc_macro]
pub fn entity(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as EntityFile);

    input.expand().into()
}

struct EntityFile {
    entities: Vec<Entity>,
}

impl EntityFile {
    fn expand(&self) -> proc_macro2::TokenStream {
        let entities = self.entities.iter().map(|e| e.expand());
        quote! {
            #(#entities)*
        }
    }
}

impl Parse for EntityFile {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut entities = Vec::new();

        while !input.is_empty() {
            entities.push(input.parse()?);
        }

        Ok(Self { entities })
    }
}

struct Entity {
    attrs: Vec<Attribute>,
    vis: Visibility,
    name: Ident,
    members: Vec<Member>,
}

impl Entity {
    fn expand(&self) -> proc_macro2::TokenStream {
        let attrs = &self.attrs;
        let vis = &self.vis;
        let entity_name = &self.name;

        let mut fields = quote! {};
        let mut consts = quote! {};

        for member in &self.members {
            let member_attrs = &member.attrs;
            match &member.inner {
                MemberInner::Field(Field { vis, name, ty }) => fields.extend(quote! {
                    #(#member_attrs)* #vis #name: #ty,
                }),
                MemberInner::Const(EntityConst { name, value }) => consts.extend(quote! {
                    #(#member_attrs)* pub const #name: #entity_name = #entity_name(::velum_entity::RawSlot::new(#value));
                }),
            }
        }

        let inner_name = Ident::new(&format!("{entity_name}Inner"), entity_name.span());

        let inner_docs = format!("The internal representation of the entity [`{entity_name}`].");

        quote! {
            #[doc = #inner_docs]
            #vis struct #inner_name {
                #fields
            }

            #( #[#attrs] )*
            #[derive(Clone, Copy, PartialEq, Eq, Hash)]
            #[repr(transparent)]
            #vis struct #entity_name(::velum_entity::RawSlot);

            impl #entity_name {
                #consts
            }

            impl ::velum_entity::Entity for #entity_name {
                type Value = #inner_name;

                #[track_caller]
                fn new(slot: ::velum_entity::RawSlot) -> Self {
                    Self(slot)
                }

                fn raw(&self) -> ::velum_entity::RawSlot {
                    self.0
                }
            }

            impl ::std::fmt::Debug for #entity_name {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    ::std::fmt::Debug::fmt(&self.0, f)
                }
            }
        }
    }
}

impl Parse for Entity {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;

        let vis: Visibility = input.parse()?;

        input.parse::<Token![struct]>()?;

        let name: Ident = input.parse()?;

        let content;
        syn::braced!(content in input);

        let mut members = Vec::new();

        while !content.is_empty() {
            members.push(content.parse()?);
        }

        Ok(Self {
            attrs,
            vis,
            name,
            members,
        })
    }
}

struct Member {
    attrs: Vec<Attribute>,
    inner: MemberInner,
}

impl Parse for Member {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let inner = input.parse()?;

        Ok(Member { attrs, inner })
    }
}

enum MemberInner {
    Field(Field),
    Const(EntityConst),
}

impl Parse for MemberInner {
    fn parse(input: ParseStream) -> Result<Self> {
        if input.peek(Token![const]) {
            Ok(MemberInner::Const(input.parse()?))
        } else {
            Ok(MemberInner::Field(input.parse()?))
        }
    }
}

struct Field {
    vis: Visibility,
    name: Ident,
    ty: Type,
}

impl Parse for Field {
    fn parse(input: ParseStream) -> Result<Self> {
        let vis: Visibility = input.parse()?;

        let name = input.parse()?;

        input.parse::<Token![:]>()?;

        let ty = input.parse()?;

        input.parse::<Token![,]>()?;

        Ok(Self { vis, name, ty })
    }
}

struct EntityConst {
    name: Ident,
    value: Expr,
}

impl Parse for EntityConst {
    fn parse(input: ParseStream) -> Result<Self> {
        input.parse::<Token![const]>()?;

        let name = input.parse()?;

        input.parse::<Token![=]>()?;

        let value = input.parse()?;

        input.parse::<Token![,]>()?;

        Ok(Self { name, value })
    }
}
