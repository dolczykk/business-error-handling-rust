mod account;
mod transaction;

use anyhow::Context;
use rust_decimal::Decimal;

use crate::{account::Account, transaction::transfer};

fn main() -> anyhow::Result<()> {
    let mut maria = Account::new(1, "Maria".to_owned(), Decimal::new(1000, 0))
        .expect("example account must be valid");
    let mut adam = Account::new(2, "Adam".to_owned(), Decimal::new(2000, 0))
        .expect("example account must be valid");

    let amount = Decimal::new(4000, 0);

    println!("Current balances: {}, {}", maria, adam);

    let context = format!(
        "Failed to transfer {amount} from {} to {}",
        maria.name, adam.name
    );

    transfer(&mut maria, &mut adam, amount).context(context)?;

    println!("Transfer completed: {}, {}", maria, adam);

    Ok(())
}
