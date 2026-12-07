use rust_decimal::Decimal;
use std::fmt;
use thiserror::Error;

#[derive(Debug)]
pub struct Account {
    pub id: i32,
    pub name: String,
    pub money: Decimal,
}

#[derive(Debug, Error)]
pub enum AccountError {
    #[error("account id must be positive")]
    InvalidId,
    #[error("account name must not be blank")]
    InvalidName,
    #[error("account balance must not be negative")]
    NegativeBalance,
}

impl Account {
    pub fn new(id: i32, name: String, money: Decimal) -> Result<Self, AccountError> {
        if id <= 0 {
            return Err(AccountError::InvalidId);
        }

        if name.trim().is_empty() {
            return Err(AccountError::InvalidName);
        }

        if money < Decimal::ZERO {
            return Err(AccountError::NegativeBalance);
        }

        Ok(Self { id, name, money })
    }
}

impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {}", self.name, self.money)
    }
}
