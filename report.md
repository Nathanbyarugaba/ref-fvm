# Defensive Security Report: FVM Consensus Determinism

## 1. Codebase Map
The FVM (Filecoin Virtual Machine) repository separates its logic into distinct boundaries.
- **Consensus Engine & Block Validation:** Boundaries exist mostly as `Externs` in `fvm/src/externs/mod.rs` (providing randomness, block tipsets, and validating faults). The executor (`DefaultExecutor` in `fvm/src/executor/default.rs`) interacts with these via the kernel (`DefaultKernel`).
- **State Transition & VM:** `Machine` (`fvm/src/machine/default.rs`) manages the high-level VM context. The `CallManager` constructs the actor call stack, mapping methods to underlying `Kernel` context execution.
- **Storage & State Roots:** `StateTree` (`fvm/src/state_tree.rs`) handles the state roots via `Hamt` and `HistoryMap` undo buffers. It avoids thread-safety by forcing synchronous evaluation. Serialization heavily leverages `fvm_ipld_encoding` utilizing CBOR.
- **Gas Calculations:** Gas operations (`fvm/src/gas/`) determine bounds correctly using `GasCharge` mapping and pricing, maintaining strict limits enforced per instruction and external API hit.

## 2. Consensus-Safety Assumptions
1. **Parallel Execution Must Not Leak Determinism:** Execution uses multiple threads/instances but restricts sharing. Non-determinism via map iterators (e.g., `HashMap`) must not impact state computation. `HistoryMap` correctly encapsulates internal caches without exposing arbitrary iteration orders into execution bounds.
2. **Deterministic Randomness:** All randomness (`get_randomness_from_tickets`, `get_randomness_from_beacon`) is drawn solely from consensus via `Externs`. The VM itself generates no entropy.
3. **Floating Point Operations:** Prohibited entirely. The codebase strictly utilizes integral amounts (`TokenAmount`) and scaled gas logic without `f32`/`f64`.
4. **Platform Dependence:** Standard operations execute in a `wasmtime` environment with fixed determinism (fuel metering replaces system timers). Limits use explicit sizes instead of platform pointers where possible. Memory allocation growth (`MemoryLimiter`) explicitly intercepts and records limits independently of platform allocator overhead.

## 3. High-Risk Modules
- `fvm/src/gas/timer.rs`: The presence of `GasTimer` checking actual elapsed execution duration is risky. However, it is structurally mitigated because `other_gas` bounds the cost and duration checks are purely for trace outputs (or benchmarks), explicitly disabled during core consensus charge bounds which operate solely on fuel offsets and static cost values.
- `ipld/hamt`: Map structure iterating using hash key bounds. Deterministic keys enforce correct order, and `HashMap` in memory correctly caches without enforcing state order into consensus.
- `fvm/src/history_map.rs`: Crucial to correctly rollback state transitions upon faults, ensuring that reverted inner calls do not accidentally leave map diffs that leak into the state root upon `flush`.

## 4. Tests Added & Invariants Checked
- **Determinism Check:** Added `determinism_test.rs` under `testing/integration/tests` to verify memory state. It launches dual independent tests verifying that the exact same external `Message` generates identically matched state roots and execution results. This bounds both map differences and potential environment-specific initialization diffs.

## 5. Findings & Recommendations
- **Findings:** The FVM enforces strong boundaries by isolating system context out of actor space. Gas mechanisms scale effectively without risking underlying hardware limit breaches. `HistoryMap` prevents caching non-determinism during complex nested calls. `BTreeMap` is properly used where required, while `HashMap` is reserved exclusively for un-iterated or deterministic-hash lookups.
- **Recommendations:** Ensure future features requiring randomness strictly depend on the `Externs` layer and avoid any underlying `std::time::Instant` logic except for trace debugging via `GasTimer` which must never mutate state trees. Ensure the node bindings strictly sanitize block mempool outputs before invoking the executor.
