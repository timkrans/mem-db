use crate::value::Value;
use super::tokenizer::Token;

#[derive(Debug)]
pub struct SqlQuery {
    pub table: String,
    pub select: Vec<String>,
    pub where_clause: Option<(String, Value)>,
    pub order_by: Option<String>,
    pub limit: usize,
}

pub fn parse(tokens: Vec<Token>) -> SqlQuery {
    let mut table = String::new();
    let mut select = Vec::new();
    let mut where_clause = None;
    let mut order_by = None;
    let mut limit = 5;

    let mut i = 0;

    while i < tokens.len() {
        match &tokens[i] {
            Token::Select => {
                i += 1;
                match &tokens[i] {
                    Token::Star => select.push("*".into()),
                    Token::Identifier(col) => select.push(col.clone()),
                    _ => {}
                }
            }

            Token::From => {
                if let Some(Token::Identifier(name)) = tokens.get(i + 1) {
                    table = name.clone();
                }
                i += 2;
                continue;
            }

            Token::Where => {
                if let (
                    Some(Token::Identifier(col)),
                    Some(Token::Equals),
                    Some(val_token)
                ) = (tokens.get(i+1), tokens.get(i+2), tokens.get(i+3)) {

                    let value = match val_token {
                        Token::String(s) => Value::Text(s.clone()),
                        Token::Identifier(s) => {
                            if let Ok(n) = s.parse::<i64>() {
                                Value::Int(n)
                            } else {
                                Value::Text(s.clone())
                            }
                        }
                        _ => Value::Null
                    };

                    where_clause = Some((col.clone(), value));
                }
            }

            Token::Order => {
                if let Some(Token::Identifier(col)) = tokens.get(i + 2) {
                    order_by = Some(col.clone());
                }
            }

            Token::Limit => {
                if let Some(Token::Identifier(num)) = tokens.get(i + 1) {
                    limit = num.parse().unwrap_or(5);
                }
            }

            _ => {}
        }

        i += 1;
    }

    SqlQuery {
        table,
        select,
        where_clause,
        order_by,
        limit,
    }
}
