use super::*;
use soroban_sdk::symbol_short;

#[test]
fn an_unknown_item_is_a_named_error() {
    let env = Env::default();
    let id = env.register(Shop, ());
    let client = ShopClient::new(&env, &id);
    let item = symbol_short!("coffee");

    assert_eq!(client.try_in_stock(&item), Err(Ok(Error::UnknownItem)));

    env.as_contract(&id, || {
        env.storage()
            .instance()
            .set(&DataKey::Stock(item.clone()), &3u32)
    });
    assert!(client.in_stock(&item));
}
