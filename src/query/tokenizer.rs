#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Select,
    From,
    Where,
    Order,
    By,
    Limit,
    Desc,
    Identifier(String),
    String(String),
    Equals,
    Star,
}

pub fn tokenize(input: &str) -> Vec<Token> {
    let mut tokens = Vec::new();

    for word in input.split_whitespace() {
        match word.to_uppercase().as_str() {
            "SELECT" => tokens.push(Token::Select),
            "FROM" => tokens.push(Token::From),
            "WHERE" => tokens.push(Token::Where),
            "ORDER" => tokens.push(Token::Order),
            "BY" => tokens.push(Token::By),
            "LIMIT" => tokens.push(Token::Limit),
            "DESC" => tokens.push(Token::Desc),
            "*" => tokens.push(Token::Star),
            "=" => tokens.push(Token::Equals),
            _ => {
                if word.starts_with('"') && word.ends_with('"') {
                    tokens.push(Token::String(
                        word.trim_matches('"').to_string()
                    ));
                } else {
                    tokens.push(Token::Identifier(word.to_string()));
                }
            }
        }
    }

    tokens
}
