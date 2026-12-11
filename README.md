# meta-signal-lojix

The privileged Signal contract for the Lojix deployment Nexus. The authored
contract is `ethos/signal.ethos`; Ethos Zero generates its `Input`, `Output`,
and named payload types and the build rejects stale generated Rust.

**Dispatch:** the n-th output answers the n-th input, so the generated
`Answering` pairs each input with the output at its position: `Configure` with
`Configured`, `ReverseConfiguration` with `ConfigurationReversed`, `Retire`
with `Retired`, `Pin` with `Pinned`, `Deploy` with `DeployAccepted`, `Test`
with `Tested` and `Unpin` with `Unpinned`. The refusals and the reaction
(`DeployTerminal`) follow them. `the_nth_output_answers_the_nth_input` proves
the pairing, and `every_output_reads_and_prints_by_its_head` proves that each
output reads and prints under its own head. The signal-lojix heads that
payloads carry are tuple newtypes: `signal_lojix::NodeName("zeus".into())`,
`.0` to read it.

The default crate provides portable rkyv `Signal<T>` bytes without Datom. The
optional `datom` feature enables the final text chain for the privileged CLI.
Transport framing and authorization remain runtime responsibilities.
