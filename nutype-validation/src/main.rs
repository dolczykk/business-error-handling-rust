mod account;
mod transaction;

use account::Account;
use anyhow::Context;
use rust_decimal::Decimal;
use transaction::{TransferAmount, transfer};

fn main() -> anyhow::Result<()> {
    let mut maria = Account::new(1, "Maria".to_owned(), Decimal::new(1000, 0))?;
    let mut adam = Account::new(2, "Adam".to_owned(), Decimal::new(2000, 0))?;

    let amount = TransferAmount::try_new(Decimal::new(-100, 0));
    assert!(amount.is_err());

    let amount = TransferAmount::try_new(Decimal::new(100, 0))
        .expect("transfer amount must be greater than zero");

    println!("Current balances: {}, {}", maria, adam);
    let context = format!("failed to transfer {amount:?} from {maria} to {adam}");
    transfer(&mut maria, &mut adam, amount).with_context(|| context)?;

    println!("Transfer completed: {}, {}", maria, adam);

    Ok(())
}
