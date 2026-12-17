// 212: Putting it together: a calculator
//
// A complete small program that uses enums, pattern matching, iterators, error
// types, traits, recursion and tests. It splits the text into tokens, then
// evaluates it, giving * and / priority over + and -.
//
// Try: ./run 212 "2 * (3 + 4) - 1"
//
// Test with: cargo test --bin 212_calculator
//
// Run: ./run 212

use std::fmt;
use std::iter::Peekable;
use std::process::ExitCode;
use std::vec::IntoIter;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Number(f64),
    Symbol(char), // one of + - * / ( )
}

#[derive(Debug, PartialEq)]
enum CalcError {
    BadCharacter(char),
    BadNumber(String),
    Unexpected(Option<Token>), // None: the text ended too early
    DivisionByZero,
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CalcError::BadCharacter(c) => write!(f, "unknown character {c:?}"),
            CalcError::BadNumber(text) => write!(f, "{text:?} is not a number"),
            CalcError::Unexpected(Some(Token::Number(n))) => write!(f, "unexpected {n}"),
            CalcError::Unexpected(Some(Token::Symbol(c))) => write!(f, "unexpected {c:?}"),
            CalcError::Unexpected(None) => write!(f, "something is missing at the end"),
            CalcError::DivisionByZero => write!(f, "division by zero"),
        }
    }
}

impl std::error::Error for CalcError {}

fn tokenize(text: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable(); // peek: look without taking

    while let Some(&c) = chars.peek() {
        match c {
            ' ' => {
                chars.next();
            }
            '0'..='9' | '.' => {
                let mut number = String::new();
                while let Some(d) = chars.next_if(|d| d.is_ascii_digit() || *d == '.') {
                    number.push(d);
                }
                let value = number.parse().map_err(|_| CalcError::BadNumber(number))?;
                tokens.push(Token::Number(value));
            }
            '+' | '-' | '*' | '/' | '(' | ')' => {
                tokens.push(Token::Symbol(c));
                chars.next();
            }
            _ => return Err(CalcError::BadCharacter(c)),
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

impl Parser {
    /// Takes the next token if it is one of `symbols`.
    fn accept(&mut self, symbols: &str) -> Option<char> {
        match self.tokens.peek() {
            Some(&Token::Symbol(c)) if symbols.contains(c) => {
                self.tokens.next();
                Some(c)
            }
            _ => None,
        }
    }

    /// sum = product, then any number of "+ product" or "- product"
    fn sum(&mut self) -> Result<f64, CalcError> {
        let mut value = self.product()?;
        while let Some(operator) = self.accept("+-") {
            let right = self.product()?;
            value = if operator == '+' { value + right } else { value - right };
        }
        Ok(value)
    }

    /// product = atom, then any number of "* atom" or "/ atom"
    fn product(&mut self) -> Result<f64, CalcError> {
        let mut value = self.atom()?;
        while let Some(operator) = self.accept("*/") {
            let right = self.atom()?;
            value = match operator {
                '*' => value * right,
                _ if right == 0.0 => return Err(CalcError::DivisionByZero),
                _ => value / right,
            };
        }
        Ok(value)
    }

    /// atom = a number, "- atom", or "( sum )"
    fn atom(&mut self) -> Result<f64, CalcError> {
        match self.tokens.next() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::Symbol('-')) => Ok(-self.atom()?),
            Some(Token::Symbol('(')) => {
                let value = self.sum()?;
                match self.accept(")") {
                    Some(_) => Ok(value),
                    None => Err(CalcError::Unexpected(self.tokens.next())),
                }
            }
            other => Err(CalcError::Unexpected(other)),
        }
    }
}

fn evaluate(text: &str) -> Result<f64, CalcError> {
    let mut parser = Parser { tokens: tokenize(text)?.into_iter().peekable() };
    let value = parser.sum()?;
    match parser.tokens.next() {
        None => Ok(value),
        extra => Err(CalcError::Unexpected(extra)),
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let text = if arguments.is_empty() {
        String::from("2 * (3 + 4) - 1")
    } else {
        arguments.join(" ")
    };

    match evaluate(&text) {
        Ok(value) => {
            println!("{text} = {value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_priority_and_parentheses() {
        assert_eq!(evaluate("2 + 3 * 4"), Ok(14.0));
        assert_eq!(evaluate("(2 + 3) * 4"), Ok(20.0));
        assert_eq!(evaluate("10 - 2 - 3"), Ok(5.0));
        assert_eq!(evaluate("-(1 + 1) / 4"), Ok(-0.5));
    }

    #[test]
    fn reports_errors() {
        assert_eq!(evaluate("1 / 0"), Err(CalcError::DivisionByZero));
        assert_eq!(evaluate("1 +"), Err(CalcError::Unexpected(None)));
        assert_eq!(evaluate("2 x 3"), Err(CalcError::BadCharacter('x')));
        assert_eq!(evaluate("1.2.3"), Err(CalcError::BadNumber(String::from("1.2.3"))));
        assert_eq!(evaluate("1 2"), Err(CalcError::Unexpected(Some(Token::Number(2.0)))));
    }
}

// TRY IT: add a ^ operator for powers (2 ^ 3 ^ 2 is 512, since it groups from
// the right), then a test for it. You have finished the course!
//
// Next: ./quiz 22 (Programs)
