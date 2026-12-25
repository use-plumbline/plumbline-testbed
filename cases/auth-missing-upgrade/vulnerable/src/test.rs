use super::*;
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::Bytes;

/// The smallest module the host accepts as a contract: an empty one that names the
/// protocol it was built for.
fn other_code(env: &Env) -> BytesN<32> {
    let mut wasm = Bytes::from_slice(env, b"\0asm\x01\0\0\0\0\x1e\x11contractenvmetav0");
    wasm.extend_from_array(&[0, 0, 0, 0]);
    wasm.extend_from_array(&env.ledger().get().protocol_version.to_be_bytes());
    wasm.extend_from_array(&[0, 0, 0, 0]);
    env.deployer().upload_contract_wasm(wasm)
}

#[test]
fn a_stranger_replaces_the_code() {
    let env = Env::default();
    let id = env.register(Upgradable, (Address::generate(&env),));
    let client = UpgradableClient::new(&env, &id);
    assert!(client.try_admin().is_ok());

    client.upgrade(&other_code(&env));

    // The contract's functions are gone: it now runs the stranger's code.
    assert!(client.try_admin().is_err());
}
