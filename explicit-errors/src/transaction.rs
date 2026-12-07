use core::fmt;

use rust_decimal::Decimal;

use crate::account::Account;

#[derive(Debug, PartialEq, Eq)]
pub enum TransferError {
    InsufficientFunds,
    InvalidAmount,
    BalanceOverflow,
}

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsufficientFunds => write!(f, "There is not enough money in the account."),
            Self::InvalidAmount => write!(f, "The amount must be greater than zero."),
            Self::BalanceOverflow => write!(f, "The recipient's balance cannot hold this amount."),
        }
    }
}

impl std::error::Error for TransferError {}

pub fn transfer(
    from: &mut Account,
    to: &mut Account,
    amount: Decimal,
) -> Result<(), TransferError> {
    if amount <= Decimal::ZERO {
        return Err(TransferError::InvalidAmount);
    }

    if from.money < amount {
        return Err(TransferError::InsufficientFunds);
    }

    let recipient_balance = to
        .money
        .checked_add(amount)
        .ok_or(TransferError::BalanceOverflow)?;

    from.money -= amount;
    to.money = recipient_balance;

    Ok(())
}
