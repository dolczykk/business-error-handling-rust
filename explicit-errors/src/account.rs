use rust_decimal::Decimal;
use std::fmt;

#[derive(Debug)]
pub struct Account {
    pub id: i32,
    pub name: String,
    pub money: Decimal,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AccountError {
    InvalidId,
    InvalidName,
    NegativeBalance,
}

impl fmt::Display for AccountError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId => write!(f, "account id must be positive"),
            Self::InvalidName => write!(f, "account name must not be blank"),
            Self::NegativeBalance => write!(f, "account balance must not be negative"),
        }
    }
}

impl std::error::Error for AccountError {}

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
