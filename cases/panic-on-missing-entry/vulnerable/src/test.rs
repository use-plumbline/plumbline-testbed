use super::*;
use soroban_sdk::symbol_short;
use soroban_sdk::xdr::ScErrorType;

#[test]
fn an_unknown_item_fails_without_saying_why() {
    let env = Env::default();
    let client = PricesClient::new(&env, &env.register(Prices, ()));

    let Err(Ok(error)) = client.try_price(&symbol_short!("nothing")) else {
        panic!("a price came back");
    };
    // The host's own error, not one the contract defined.
    assert!(!error.is_type(ScErrorType::Contract));
}
