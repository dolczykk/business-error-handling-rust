use garde::Validate;
use rust_decimal::Decimal;
use thiserror::Error;

use crate::account::Account;

#[derive(Debug, Validate)]
pub struct TransferContext<'a> {
    #[garde(skip)]
    pub from: &'a mut Account,
    #[garde(custom(validate_recipient(self.from.id)))]
    pub to: &'a mut Account,
    #[garde(custom(validate_amount(self.from.money)))]
    pub amount: Decimal,
}

fn validate_amount(sender_balance: Decimal) -> impl FnOnce(&Decimal, &()) -> garde::Result {
    move |amount, _| {
        if *amount <= Decimal::ZERO {
            return Err(garde::Error::new("the amount must be greater than zero"));
        }

        if *amount > sender_balance {
            return Err(garde::Error::new("insufficient funds"));
        }

        Ok(())
    }
}

fn validate_recipient(sender_id: i32) -> impl FnOnce(&&mut Account, &()) -> garde::Result {
    move |recipient, _| {
        if recipient.id == sender_id {
            return Err(garde::Error::new(
                "cannot transfer money to the same account",
            ));
        }

        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum TransferError {
    #[error("invalid transfer command")]
    InvalidTransfer(#[from] garde::Report),
    #[error("failed to calculate the sender's balance")]
    BalanceUnderflow,
    #[error("the recipient's balance cannot hold this amount")]
    BalanceOverflow,
}

pub fn transfer(context: TransferContext<'_>) -> Result<(), TransferError> {
    context.validate()?;

    let sender_balance = context
        .from
        .money
        .checked_sub(context.amount)
        .ok_or(TransferError::BalanceUnderflow)?;
    let recipient_balance = context
        .to
        .money
        .checked_add(context.amount)
        .ok_or(TransferError::BalanceOverflow)?;

    context.from.money = sender_balance;
    context.to.money = recipient_balance;

    Ok(())
}
