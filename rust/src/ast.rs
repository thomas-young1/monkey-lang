use std::fmt::{format, Display};

pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Expression {}

impl Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TODO")
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    LetStatement { name: String, value: Expression },
    ReturnStatement(Expression),
    Expression(Expression),
}

impl Display for Statement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Statement::*;
        let res = match self {
            LetStatement { name, value } => format!("LET ({}) = {}", name, value),
            ReturnStatement(expr) => format!("RETURN {}", expr),
            Expression(expr) => format!("EXPR STMT {}", expr),
        };

        write!(f, "{}", res)
    }
}
