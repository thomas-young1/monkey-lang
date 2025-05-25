use crate::{
    ast::{self, Expression, Statement},
    lexer, token,
};
use std::fmt::Display;

struct Parser<'a> {
    lexer: &'a mut lexer::Lexer,
    errors: Vec<String>,

    cur_token: token::Token,
    peek_token: token::Token,
}

enum Precedence {
    Lowest = 1,
    Equals,
    LessGreater,
    Sum,
    Product,
    Prefix,
    Call,
}

#[derive(Debug)]
enum ParseError {
    ExpectedToken {
        expected: token::Token,
        actual: token::Token,
    },
}

type PrefixParseFn = fn() -> Expression;
type InfixParseFn = fn(Expression) -> Expression;

impl Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ParseError::*;
        match self {
            ExpectedToken { expected, actual } => {
                write!(f, "Expected {}, found {}", expected, actual)
            }
        }
    }
}

impl<'a> Parser<'a> {
    fn new(l: &mut lexer::Lexer) -> Parser {
        let cur_token = l.next_token();
        let peek_token = l.next_token();

        Parser {
            lexer: l,
            errors: Vec::new(),
            cur_token,
            peek_token,
        }
    }

    fn get_prefix_parse_fn(&self, token: token::Token) -> Option<PrefixParseFn> {
        match token {
            token::Token::Ident(_) => self.parse_identifer,
            _ => None,
        }
    }

    fn get_infix_parse_fn(token: token::Token) -> Option<PrefixParseFn> {
        match token {
            _ => None,
        }
    }

    fn next_token(&mut self) {
        self.cur_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();
    }

    pub fn parse_program(&mut self) -> Result<ast::Program, ParseError> {
        let mut program = ast::Program {
            statements: Vec::new(),
        };

        while self.cur_token != token::Token::Eof {
            let stmt = self.parse_statement()?;
            program.statements.push(stmt);
        }

        return Ok(program);
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        match self.cur_token.clone() {
            token::Token::Let => self.parse_let_statement(),
            token::Token::Return => self.parse_return_statement(),
            other => self.parse_expression_statement(),
        }
    }

    fn parse_let_statement(&mut self) -> Result<Statement, ParseError> {
        let ident = match self.peek_token.clone() {
            token::Token::Ident(ident) => {
                self.next_token();
                ident
            }
            actual => {
                return Err(ParseError::ExpectedToken {
                    expected: token::Token::Ident("".into()),
                    actual,
                })
            }
        };

        self.accept_and_advance(token::Token::Assign)?;

        while !self.cur_token_is(token::Token::Semicolon) {
            self.next_token();
        }
        self.next_token();

        return Ok(Statement::LetStatement {
            name: ident,
            value: Expression {},
        });
    }

    fn parse_return_statement(&mut self) -> Result<Statement, ParseError> {
        while !self.cur_token_is(token::Token::Semicolon) {
            println!("cur token loop {}", self.cur_token);
            self.next_token();
        }
        self.next_token();
        return Ok(Statement::ReturnStatement(Expression {}));
    }

    fn parse_expression_statement(&mut self) -> Result<Statement, ParseError> {
        let expr = self.parse_expression(Precedence::Lowest);

        if self.peek_token == token::Token::Semicolon {
            self.next_token();
        }

        return Statement::Expression(expr);
    }

    fn parse_expression(&mut self, precedence: Precedence) -> Result<Statement, ParseError> {
        let prefix = get_prefix_parse_fn(self.cur_token);
    }

    fn parse_identifer(&mut self) -> Expression {
        // TODO: go back and figure out if we really need the identifier struct or not
        // how would parsing iddentifiers look otherwise?
        return Ident;
    }

    fn cur_token_is(&self, t: token::Token) -> bool {
        return self.cur_token == t;
    }

    fn accept_and_advance(&mut self, expected: token::Token) -> Result<token::Token, ParseError> {
        if self.peek_token == expected {
            let token = self.peek_token.clone();
            self.next_token();
            return Ok(token);
        }

        Err(ParseError::ExpectedToken {
            expected,
            actual: self.peek_token.clone(),
        })
    }

    //fn peek_token_is(&self, t: token::Token) -> bool {
    //    return self.peek_token == t;
    //}

    //fn expect_peek(&mut self, t: token::Token) -> bool {
    //    if self.peek_token_is(t) {
    //        self.next_token();
    //        return true;
    //    }
    //
    //    return false;
    //}
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_let_statements() {
        let input = r#"let x = 5;
let y = 10;
let foobar = 838383;"#;

        let mut lex = lexer::Lexer::new(input.into());
        let mut p = Parser::new(&mut lex);
        let program = p.parse_program();
        let program = match program {
            Ok(p) => p,
            Err(err) => panic!("{}", err),
        };

        let expected_idents = vec!["x", "y", "foobar"];

        assert_eq!(program.statements.len(), expected_idents.len());

        for (i, expected) in expected_idents.iter().enumerate() {
            let statement = program.statements[i].clone();
            let result = test_let_statement(statement, *expected);
            assert_eq!(result, true);
        }
    }

    fn test_let_statement(stmt: ast::Statement, name: &str) -> bool {
        match stmt {
            ast::Statement::LetStatement {
                name: stmt_name,
                value: _,
            } => stmt_name == name,
            _ => false,
        }
    }

    #[test]
    fn test_return_statements() {
        let input = r#"return 5;
return 10;
return 993322;"#;

        let mut lex = lexer::Lexer::new(input.into());
        let mut p = Parser::new(&mut lex);
        let program = p.parse_program();
        let program = match program {
            Ok(p) => p,
            Err(err) => panic!("{}", err),
        };

        assert_eq!(program.statements.len(), 3);
    }

    #[test]
    fn test_identifier_expression() {
        let input = "foobar;";
        let mut lex = lexer::Lexer::new(input.into());
        let mut p = Parser::new(&mut lex);
        let program = p.parse_program();
        let program = match program {
            Ok(p) => p,
            Err(err) => panic!("{}", err),
        };

        assert_eq!(program.statements.len(), 1);

        let stmt = program.statements[0].clone();

        match stmt {
            Statement::Expression(expr) => (),
            actual => panic!("statement is not expression, got {}", actual),
        }
    }
}
