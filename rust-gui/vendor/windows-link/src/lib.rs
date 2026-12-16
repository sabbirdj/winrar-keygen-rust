use proc_macro::{TokenStream, TokenTree};

fn unquote(value: &str) -> String {
    value
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(value)
        .to_owned()
}

#[proc_macro]
pub fn link(input: TokenStream) -> TokenStream {
    let tokens: Vec<TokenTree> = input.into_iter().collect();
    if tokens.len() < 3 {
        return TokenStream::new();
    }

    let (TokenTree::Literal(library), TokenTree::Literal(abi)) = (&tokens[0], &tokens[1]) else {
        return TokenStream::new();
    };

    let _library = unquote(&library.to_string());
    let abi = unquote(&abi.to_string());

    let mut index = 2;
    let mut link_name = None;
    if let Some(TokenTree::Literal(name)) = tokens.get(2) {
        link_name = Some(unquote(&name.to_string()));
        index = 3;
    }

    let rest_stream: TokenStream = tokens[index..].iter().cloned().collect();
    let rest = rest_stream.to_string();
    let link_name_attr = link_name
        .map(|name| format!("#[link_name = \"{name}\"] "))
        .unwrap_or_default();
    let output = format!(
        "#[link(name = \"windows.0.52.0\")] extern \"{abi}\" {{ {link_name_attr}pub {rest}; }}"
    );

    output.parse().unwrap_or_else(|_| TokenStream::new())
}
