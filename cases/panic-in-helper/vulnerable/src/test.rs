use super::*;
use soroban_sdk::symbol_short;
use soroban_sdk::xdr::ScErrorType;

#[test]
fn an_unknown_item_fails_without_saying_why() {
    let env = Env::default();
    let client = ShopClient::new(&env, &env.register(Shop, ()));

    let Err(Ok(error)) = client.try_in_stock(&symbol_short!("nothing")) else {
        panic!("an answer came back");
    };
    // The host's own error, not one the contract defined.
    assert!(!error.is_type(ScErrorType::Contract));
}
