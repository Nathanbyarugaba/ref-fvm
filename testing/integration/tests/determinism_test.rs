use fvm::executor::{ApplyKind, Executor};
use fvm_integration_tests::dummy::DummyExterns;
use fvm_integration_tests::tester::{Account, Tester};
use fvm_ipld_blockstore::MemoryBlockstore;
use fvm_shared::address::Address;
use fvm_shared::econ::TokenAmount;
use fvm_shared::message::Message;
use fvm_shared::state::StateTreeVersion;
use fvm_shared::version::NetworkVersion;
use fvm_shared::METHOD_SEND;

mod bundles;
use bundles::*;

#[test]
fn test_determinism_map_and_execution() {
    let mut tester1 = new_tester(
        NetworkVersion::V21,
        StateTreeVersion::V5,
        MemoryBlockstore::default(),
    ).unwrap();

    let mut tester2 = new_tester(
        NetworkVersion::V21,
        StateTreeVersion::V5,
        MemoryBlockstore::default(),
    ).unwrap();

    let (_, sender) = tester1.create_account().unwrap();
    // Use the same sender explicitly for the second tester to match state
    tester2.create_account().unwrap();

    let receiver = Address::new_delegated(10, b"deterministic").unwrap();

    tester1.instantiate_machine(DummyExterns).unwrap();
    tester2.instantiate_machine(DummyExterns).unwrap();

    let executor1 = tester1.executor.as_mut().unwrap();
    let executor2 = tester2.executor.as_mut().unwrap();

    let msg = Message {
        from: sender,
        to: receiver,
        gas_limit: 1000000000,
        method_num: METHOD_SEND,
        sequence: 0,
        value: TokenAmount::from_atto(100),
        ..Message::default()
    };

    let res1 = executor1.execute_message(msg.clone(), ApplyKind::Explicit, 100).unwrap();
    let res2 = executor2.execute_message(msg.clone(), ApplyKind::Explicit, 100).unwrap();

    assert_eq!(res1.msg_receipt.exit_code, res2.msg_receipt.exit_code);
    assert_eq!(res1.msg_receipt.return_data, res2.msg_receipt.return_data);
    assert_eq!(res1.msg_receipt.gas_used, res2.msg_receipt.gas_used);

    let state_root1 = executor1.flush().unwrap();
    let state_root2 = executor2.flush().unwrap();

    assert_eq!(state_root1, state_root2, "Deterministic state transition failed: roots differ between executions");
}
