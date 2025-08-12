use proc_macro::TokenStream;
use syn::{parse_macro_input, punctuated::Punctuated, Expr, Token};
use quote::quote;

#[proc_macro]
pub fn introduce(input: TokenStream) -> TokenStream {
    let args = parse_macro_input!(input with Punctuated::<Expr, Token![,]>::parse_terminated);
    
    let output = match args.len() {
        0 => quote! {
            println!("Hello, World!");
        },
        1 => {
            let name = &args[0];
            quote! {
                println!("Hello, {}!", #name);
            }
        },
        2 => {
            let name = &args[0];
            let age = &args[1];
            quote! {
                println!("Hello, {}! I am {} years old.", #name, #age);
            }
        },
        _ => {
            let name = &args[0];
            let age = &args[1];
            let items_count = args.len() - 2;
            let items = args.iter().skip(2).collect::<Vec<_>>();

            quote! {
                println!("Hello, {}! I am {} years old!\nI have {} items in my backpack:", 
                    #name, #age, #items_count);
                #(
                    println!("\t{}", #items);
                )*
            }
        }
    };
    
    TokenStream::from(output)
}