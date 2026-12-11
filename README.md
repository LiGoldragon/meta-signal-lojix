# meta-signal-lojix

The privileged Signal contract for the Lojix deployment Nexus. The authored
contract is `ethos/signal.ethos`; Ethos Zero generates its `Input`, `Output`,
and named payload types and the build rejects stale generated Rust.

**Dispatch:** the n-th output answers the n-th input, so the generated
`Answering` pairs each input with the output at its position: `Configure` with
`Configured`, `ReverseConfiguration` with `ConfigurationReversed`, `Retire`
with `Retired`, `Pin` with `Pinned`, `Deploy` with `DeployAccepted`, `Test`
with `Tested`, `Unpin` with `Unpinned`, `SetTargetTool` with `TargetToolSet`,
`ReadTargetTools` with `TargetToolsRead`, `SetTargetLayout` with
`TargetLayoutSet`, and `ReadTargetLayout` with `TargetLayoutRead`. The
refusals and the reaction (`DeployTerminal`) follow them.
`the_nth_output_answers_the_nth_input` proves all eleven pairs, and
`every_output_reads_and_prints_by_its_head` checks
that each tested
output reads and prints under its own head. The signal-lojix heads that
payloads carry are tuple newtypes: `signal_lojix::NodeName("zeus".into())`,
`.0` to read it.

The default crate provides portable rkyv `Signal<T>` bytes without Datom. The
optional `datom` feature enables the final text chain for the privileged CLI.
Transport framing and authorization remain runtime responsibilities.

**Target configuration:** the owner sets the path of each program Lojix runs
on a target, `TargetTools.{ loginctl systemd-run bash systemctl runuser
nix-env }`, each optional, with `SetTargetTool`; an unset tool fails the
effect that needs it before any command runs. `TargetLayout.{
Option<HomeActivationsPath> }`, set whole with `SetTargetLayout`, is where a
system closure keeps its `home-activations.datom`, relative to the toplevel.

Horizon 0.27 changes the proposal embedded in an actualized `Deploy` or
in the test defaults of `Configure`, not operation positions. See
[UPGRADES.md](UPGRADES.md) for the client and daemon compatibility boundary.
