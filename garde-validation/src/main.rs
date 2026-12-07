mod account;
mod transaction;

use account::Account;
use garde::Validate;
use rust_decimal::Decimal;
use transaction::TransferContext;

fn main() {
    let mut sender = Account::new(1, "Maria".to_owned(), Decimal::new(1000, 0))
        .expect("example account must be valid");
    let mut recipient = Account::new(1, "Maria's other account".to_owned(), Decimal::new(500, 0))
        .expect("example account must be valid");

    let context = TransferContext {
        from: &mut sender,
        to: &mut recipient,
        amount: Decimal::new(-100, 0),
    };

    if let Err(report) = context.validate() {
        print!("{report}");
    }
}
