use std::fmt;

use nutype::nutype;
use rust_decimal::Decimal;
use thiserror::Error;

#[nutype(validate(greater_or_equal = 0), derive(Debug, Clone, Copy))]
pub struct Balance(Decimal);

#[nutype(validate(greater = 0), derive(Debug, Clone, Copy, PartialEq, Eq))]
pub struct AccountId(i32);

#[nutype(sanitize(trim), validate(not_empty), derive(Debug, Display))]
pub struct AccountName(String);

#[derive(Debug)]
pub struct Account {
    id: AccountId,
    name: AccountName,
    balance: Balance,
}

#[derive(Debug, Error)]
pub enum AccountError {
    #[error("invalid account ID")]
    InvalidId(#[from] AccountIdError),
    #[error("invalid account name")]
    InvalidName(#[from] AccountNameError),
    #[error("invalid account balance")]
    InvalidBalance(#[from] BalanceError),
}

impl Account {
    pub fn new(id: i32, name: String, balance: Decimal) -> Result<Self, AccountError> {
        Ok(Self {
            id: AccountId::try_new(id)?,
            name: AccountName::try_new(name)?,
            balance: Balance::try_new(balance)?,
        })
    }

    pub fn id(&self) -> AccountId {
        self.id
    }

    pub fn balance(&self) -> Decimal {
        self.balance.into_inner()
    }

    pub fn set_balance(&mut self, balance: Balance) {
        self.balance = balance;
    }
}

impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {}", self.name, self.balance())
    }
}
