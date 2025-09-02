use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Expr, ExprLit, Lit, Meta, MetaNameValue};

#[proc_macro_derive(SimpleEnum, attributes(simple_enum))]
pub fn derive_simple_enum(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let enum_name = input.ident;

    let mut to_str_match_arms = Vec::new();
    let mut get_code_match_arms = Vec::new();
    let mut from_code_match_arms = Vec::new();
    let mut desc_match_arms = Vec::new();
    let mut code_type = None; // 用来推断code的类型

    if let Data::Enum(data_enum) = input.data {
        for variant in data_enum.variants {
            let var_ident = variant.ident;

            let mut code_expr = None;
            let mut desc_val = None;

            // 读取 #[simple_enum(code=X, desc="Y")] - code可以是任意类型
            for attr in variant.attrs {
                if attr.path().is_ident("simple_enum") {
                    if let Meta::List(_) = &attr.meta {
                        // 使用 parse_args 来解析属性参数
                        let parsed_args: Result<
                            syn::punctuated::Punctuated<Meta, syn::Token![,]>,
                            _,
                        > = attr.parse_args_with(syn::punctuated::Punctuated::parse_terminated);

                        if let Ok(args) = parsed_args {
                            for meta in args {
                                if let Meta::NameValue(MetaNameValue { path, value, .. }) = meta {
                                    if path.is_ident("code") {
                                        // 保存整个表达式，并推断类型
                                        code_expr = Some(value.clone());

                                        // 推断code的类型
                                        if code_type.is_none() {
                                            match &value {
                                                Expr::Lit(ExprLit {
                                                    lit: Lit::Str(_), ..
                                                }) => {
                                                    code_type = Some(quote! { &str });
                                                }
                                                Expr::Lit(ExprLit {
                                                    lit: Lit::Int(_), ..
                                                }) => {
                                                    code_type = Some(quote! { i32 });
                                                }
                                                _ => {
                                                    code_type = Some(quote! { i32 });
                                                    // 默认类型
                                                }
                                            }
                                        }
                                    } else if path.is_ident("desc") {
                                        if let Expr::Lit(ExprLit {
                                            lit: Lit::Str(lit_str),
                                            ..
                                        }) = value
                                        {
                                            desc_val = Some(lit_str.value());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            let code_expr = code_expr.expect("simple_enum must have code");
            let desc = desc_val.expect("simple_enum must have desc");
            let variant_name = var_ident.to_string();

            to_str_match_arms.push(quote! {
                #enum_name::#var_ident => #variant_name,
            });
            get_code_match_arms.push(quote! {
                #enum_name::#var_ident => #code_expr,
            });
            from_code_match_arms.push(quote! {
                #code_expr => Some(#enum_name::#var_ident),
            });
            desc_match_arms.push(quote! {
                #enum_name::#var_ident => #desc,
            });
        }
    } else {
        panic!("SimpleEnum only works on enums");
    }

    let code_type = code_type.expect("Could not determine code type");

    let expanded = quote! {
        impl #enum_name {
            pub fn to_str(&self) -> &'static str {
                match self {
                    #(#to_str_match_arms)*
                }
            }

            pub fn get_code(&self) -> #code_type {
                match self {
                    #(#get_code_match_arms)*
                }
            }

            pub fn from_code(c: #code_type) -> Option<Self> {
                match c {
                    #(#from_code_match_arms)*
                    _ => None,
                }
            }

            pub fn desc(&self) -> &'static str {
                match self {
                    #(#desc_match_arms)*
                }
            }
        }
    };

    TokenStream::from(expanded)
}
