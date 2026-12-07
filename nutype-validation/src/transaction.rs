use nutype::nutype;
use thiserror::Error;

use crate::account::{Account, Balance, BalanceError};

#[nutype(validate(greater = 0), derive(Debug))]
pub struct TransferAmount(Decimal);

#[derive(Debug, Error)]
pub enum TransferError {
    #[error("cannot transfer money to the same account")]
    SameAccount,
    #[error("there is not enough money in the account")]
    InsufficientFunds,
    #[error("the recipient's balance cannot hold this amount")]
    BalanceOverflow,
    #[error("could not subtract the amount from the sender's balance")]
    BalanceArithmeticError,
    #[error("invalid resulting balance")]
    InvalidBalance(#[from] BalanceError),
}

pub fn transfer(
    from: &mut Account,
    to: &mut Account,
    amount: TransferAmount,
) -> Result<(), TransferError> {
    if from.id() == to.id() {
        return Err(TransferError::SameAccount);
    }

    let amount = amount.into_inner();
    let sender_balance = from.balance();

    if sender_balance < amount {
        return Err(TransferError::InsufficientFunds);
    }

    let sender_balance = sender_balance
        .checked_sub(amount)
        .ok_or(TransferError::BalanceArithmeticError)?;
    let recipient_balance = to
        .balance()
        .checked_add(amount)
        .ok_or(TransferError::BalanceOverflow)?;

    let sender_balance = Balance::try_new(sender_balance)?;
    let recipient_balance = Balance::try_new(recipient_balance)?;

    from.set_balance(sender_balance);
    to.set_balance(recipient_balance);

    Ok(())
}
