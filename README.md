# Business error handling in Rust

I wrote these examples for my blog post [Handling business errors in Rust](http://blog.dolczyk.rocks/blogs/handling-business-errors-in-rust/). Each example uses a bank transfer to show where to check the transfer rules and how to report a failure, such as insufficient funds.

## Examples

- [`explicit-errors`](explicit-errors/) defines a transfer error enum by hand and handles the `Result` with `match`.
- [`thiserror-anyhow`](thiserror-anyhow/) defines the transfer errors with `thiserror` and adds context with `anyhow` when the transfer fails.
- [`garde-validation`](garde-validation/) uses `garde` to validate the transfer amount and recipient against the sender's account.
- [`nutype-validation`](nutype-validation/) uses `nutype` to validate amounts and balances when creating those values.
