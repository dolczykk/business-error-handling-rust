use rust_decimal::Decimal;
use thiserror::Error;

use crate::account::Account;

#[derive(Debug, Error)]
pub enum TransferError {
    #[error("The amount must be greater than zero")]
    InvalidAmount,
    #[error("There is not enough money in the account")]
    InsufficientFunds,
    #[error("The recipient's balance cannot hold this amount")]
    BalanceOverflow,
}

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
