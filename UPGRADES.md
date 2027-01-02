# 0.15.16 — Join the five target tools and authored deployments

Renew the owner client and daemon together. The five tool positions come
from 0.15.8. Hardware and budget projections and the NodeUnreachable archive
answer come from 0.15.15. Ordinary Signal remains 0.14.16. Both earlier
owner greetings are refused before reading the changed record.

The Home roster declaration remains in the history at
[0.15.8](https://github.com/LiGoldragon/meta-signal-lojix/commit/b2ade8d).
The host-only reader does not execute a roster or offer its layout settings.

# 0.15.15 — Renew the owner pair for Horizon 0.28.0

Deploy still has one position in the owner contract. Its authored proposal
now boxes hardware facts and optional work memory budgets together. Even a
proposal without budgets must come from the matched client. The contract
source names the new annex so that a 0.15.14 peer is refused at the greeting,
before a request is read. Renew client and daemon together while idle.
The ordinary contract and the durable base Horizon definition do not change.

# 0.15.14 — Archive can name an unreachable node

`ArchiveRejected.Marked` can now carry `NodeUnreachable`: the deployment's
target could not be reached to read its retained activation unit. This is
not an activation outcome and does not end the held deployment. The new
reason follows the previous Archive reasons; their positions and the
request positions are unchanged.

Use the matched Lojix 0.33.0 daemon and owner client. A 0.15.13 owner peer
and a 0.15.14 owner peer refuse the crossed greeting as `ContractMismatch`.
The ordinary Signal is still 0.14.16; its greeting and the Matrix format
are unchanged.

# 0.15.13 — Fence out superseded proposal readers

The owner greeting names Horizon 0.27.5 actualization: an absent appended
hardware position is omitted, and an explicitly written `None` there is
refused. This changes the greeting even though the owner request positions
and archive layout are unchanged from 0.15.12. Otherwise a 0.15.12 peer
could actualize the misread six-field proposal before sending it. Use the
matched Lojix 0.32.2 or 0.32.3 daemon and owner client, with ordinary Signal
0.14.16. Crossed owner peers refuse at the greeting as `ContractMismatch`;
the ordinary greeting does not change.

# 0.15.12 — Carry the authored hardware annex

The owner greeting identifies the Horizon 0.27.4 authored definition with
its out-of-line hardware annex. It does not greet with the owner contract
of Lojix 0.32.0. This is the matched owner contract for Lojix 0.32.1 and
ordinary Signal 0.14.15. Use 0.15.13 and its matched readers for renewal:
0.15.12 does not fence out the old six-field misreading.

# 0.15.10 — Read the matched Horizon LocalMounts shape

Horizon 0.27.0 carries cluster HomeRoot and ordered user LocalMounts in
actualized host deployments and configured test defaults. The new greeting identifies this
archive; authored protocol positions outside Horizon are unchanged.
Use the matched ordinary 0.14.13 contract, daemon and both clients.

# 0.15.9 — Read microphone setters on the 0.29-compatible line

Embedded Horizon 0.26.0 user definitions carry the new list in host
submissions and configured defaults. The greeting pairs with the new
archive; owner request and response positions are otherwise unchanged.
Use the matching ordinary 0.14.12 contract, daemon and both clients.

# 0.15.8 — Declare target tools and Home roster layout

The owner selects the target paths for systemctl, runuser and nix-env
through `SetTargetTool`. Its receipt and `ReadTargetTools` return those
paths after systemd-run and bash. `SetTargetLayout` declares the optional
relative path of the embedded Home roster; `ReadTargetLayout` returns it.
`Deploy` remains host-only. This wire revision uses the ordinary Home
report contract and moves with the corresponding daemon and clients.

# 0.15.7 — Read Horizon UsageBeat

Use Horizon 0.25.2 with ordinary contract 0.14.10. A typed host deployment
carries UsageBeat through Datom and the privileged Signal archive. No
authored owner positions change. Move the daemon and both clients together.

# 0.15.6 — The privileged query bears its greeting

The generated `Input` identifies this contract from its existing authored
Ethos. The matched ordinary contract is 0.14.8. Neither archive shape
changes. Use this with the greeting-aware daemon and clients.

# 0.15.5 — Host deployment and typed Reconcile evidence

The deployment request is now `Deploy.{ host fields }`, not
`Deploy.Host.{ ... }`. There is no backend position or standalone
deployment action. This changes both the text and wire contract. Retirement
of an existing user-environment generation is a separate cleanup request. Target tools are
SystemdRun and Bash, the two tools effects use.

Reconcile evidence distinguishes RunningSystem, SystemProfile and
SelectedSystem. These fields carry the same LinkReading vocabulary,
but the type names the source of each observation.

Move these contracts with the daemon and clients. The old archive layout
is not a wire compatibility contract.

# 0.15.3 to 0.15.4

Uses Horizon 0.25.0 (`cd345a7e`) alongside Signal Lojix 0.14.5.
A fresh host submission embeds the current Horizon definition, including the
media-center session and HomeRoot positions. No previous definition shape is
accepted at owner ingress. Move the daemon and both clients together.

# 0.15.2 to 0.15.3

The matched ordinary Signal dependency is 0.14.4 at `37d67a00`. The meta
contract adds the mainline `Archive` and `Reconcile` requests, results and
typed observations, plus `UnsupportedDeployAction`. Inputs and successful
outputs are paired in the authored order. Output discriminants shift where
these cases are inserted; move the daemon and all privileged peers together.

The retired `Deploy.UserEnvironment` case remains only as the opaque
`ReservedDeployArchive` reservation at its old tag and archive width. Its
Datom spelling is not accepted and it cannot be admitted. Activation backend
tag zero likewise remains reserved through the ordinary contract. The
separate `RetirementRequest.UserEnvironment` operation remains available.
This is a contract port only; it does not restore standalone Home deployment
effects.

The Reconcile observation keeps one shared `LinkReading` type. Its positions
read the running system, system profile and selected boot entry respectively.
Archive and Reconcile refusals name no marker when the store cannot read it.

# 0.15.1 to 0.15.2

When the store cannot read the current commit sequence, the reply names no
marker. Each of `RejectedPin`, `RejectedUnpin`, `RejectedRetire`, `RejectedTest`
and `RefusedDeploy` is now either `Marked` with its old reason and real marker,
or `CommitSequenceUnreadable` with no payload. No marker is invented. The
ordinary Signal dependency moves to its matching marker-refusal release
(`f61fdace`).
This changes the wire; all peers move together. No stored record holds one of
these refusals.

# 0.15.0 to 0.15.1

Owner contract integrates the canonical paired output protocol and adds the configured target-tool operations (`SetTargetTool`/`ReadTargetTools`) with `TargetTools` and `TargetToolsRejected` outputs. Inputs and outputs are generated with the rooted Horizon/signal-lojix imports and vector heads; the paired output order is preserved. The contract remains on Horizon 0.24.0 and the pinned train dependencies. Ordinary 0.14.1 is pinned at `f9d38ea9`. The response discriminants changed; upgrade the owner client and daemon together. An old reader can decode a different variant, not just refuse it.

# 0.14.2 to 0.15.0

Onto Ethos Zero 36.0.0, Datom Codec 0.40.0, Protos 0.37.0, Signal 13.0.0,
Horizon 0.24.0 and signal-lojix 0.14.0. The build pins ethos-zero
`e6081fccf52a60b8facd8f66b79f733f5e093689`, datom-codec
`740e59ca7f30ab6faa675537d896fb9a38f46d1c`, protos
`e1d7e966f5c2fbaa62c6fa543f1717f461eaa2a3`, signal
`5864ab82392be20e01708a01c92c2e3638c49461`, horizon-lib
`df4e4f5dec492496e901cd2c802f21878807a553` and signal-lojix
`6b26dc5e6b7aa728bcf635a2ba6ce7c39c8502c4` (branch `ethos-move-0.14.0`), one of
each in `Cargo.lock`, and build-base `a019d3d7daedec5f799fbd11ec85b432a36eb15a`.
`ethos/signal.ethos` writes `:horizon_lib:` and `:signal_lojix:` for its imports
and `⟦T⟧` for each vector; `src/generated/signal.rs` is regenerated from it by
the 36.0.0 CLI.

Breaking on the wire, in text and in the Rust API (Code Lojix's 8nff, option B):

- **The outputs are reordered** so that the n-th output answers the n-th input:
  `Configured ConfigurationReversed Retired Pinned DeployAccepted Tested
  Unpinned`, then the refusals and the reaction in their former relative order:
  `ConfigurationRejected PinRejected DeployRejected DeployRefused TestRejected
  UnpinRejected DeployTerminal RetireRejected`. Every output keeps its head,
  but the `Output` discriminants of the archived bytes change, so the daemon
  and every meta client must be this version together. Observed: an
  `UnpinRejected` of reason `GenerationNotPinned` and marker `{ 3 5 }` written
  by 0.14.2 restores on 0.15.0, with no error, as a `DeployRefused` of reason
  `ContinuationBudgetExhausted` and the same marker; the same value's datom
  text, read by its head, restores as the `UnpinRejected` it was. Ethos Zero 36 generates
  `Answering` and `impl Answerable for Input` from the order, and each input now
  pairs with its own success output. Lojix takes this in the Lojix version after
  h19y, with the Horizon change below.
- The roots are `Input` and `Output`, where 0.14.2 generated `Query` and
  `Response`; the variants keep their names. `ClientQuery` keeps its name.
- Every scalar head signal-lojix writes is a tuple newtype
  (`signal_lojix::NodeName("zeus".into())`, `.0` to read it), and so is every
  one Horizon 0.24.0 writes. A newtype prints as what it holds.
- The printer is Ethos Zero 36's: a headed structure with a next layer prints
  its elements beneath, two spaces in. Both releases read both spellings.
- The authored Ethos changed, so a digest computed from `ETHOS` changes.

Every type that embeds Horizon's `HorizonDefinition` changes its archived
layout with Horizon 0.24.0 (`MotherBoard` and the `Hardware` position that held
it are gone; `DomainProvider`, `SiteRenderer` and `PersonaCapability` are open
enums with an `Added` arm). Here that is `ActualizedDeploySubmission`, hence
`Input::Deploy`, and through signal-lojix's `LojixNexusConfiguration` and
`ConfigurationReceipt`, `Input::Configure`, `ClientQuery::Configure`,
`Output::Configured` and `Output::ConfigurationReversed`. That is the Lojix Matrix format change, taken
in its own Lojix version after h19y with a frozen writer for the 0.23.2 layout
(`writer_021`) and an upgrade; do not read a deployment or a configuration
archived by 0.14.2 with this layout, and move every peer together. Every
payload that holds no Horizon keeps its layout; the `Output` frames that carry
them still change by their discriminant, as above.

To deploy: pin meta-signal-lojix 0.15.0 with the pins above, write `Input` and
`Output` for `Query` and `Response`, construct each head with its newtype, match
the `Added` arm of the three Horizon open enums wherever they are named, and
move the daemon and both clients together. A Nix check that runs the ethos-zero
CLI writes its budget file first (`{ 4096 4096 4096 }` at
`$XDG_CONFIG_HOME/nexus/ethos-zero.datom`); this crate's checks run only the
library, which reads none.

# 0.14.1 to 0.14.2

Pin Horizon 0.23.1 (`86bbd2134d5551308582b80f21e2159e8c7e3f01`) and ordinary
Signal 0.13.2 (`e6c6f8b11b6f7aae7f6edc317210f8ee92891706`). An actualized owner
deployment can carry a node's `MemoryCeiling`, `BatteryCare` and
`MediaCenter`, and a user's `NexusDevelopment`, inside its authored Horizon
definition, in Datom and in the portable Signal archive. The owner schema and
generated contract are unchanged. Move the daemon and both clients together
before submitting one of them. This is not a Lojix store migration.

The flake builds from build-base: the committed `Cargo.nix` and
`crate-hashes.json`, build-base's nixpkgs and toolchain, and one bare input.
`checks.default` holds the tests under `default` and `datom` (compiled by
clippy-driver under `-D warnings`), `test-default`, `doc`, `fmt`, `cargo-nix`
and the two law checks. `rust-toolchain.toml` is gone.

# 0.14.0 to 0.14.1

Pin Horizon 0.22.0 (`3da00e7e9febc2589bf1df54471c2a5adca68104`) and
ordinary Signal 0.13.1 (`86ef2f7d7b5e3f84365c6c2d322b29fc4154b187`).
An actualized owner deployment carries optional `Headroom.{ Low High }`
inside its authored Horizon definition, both in Datom and in the portable
Signal archive. The owner schema and generated contract are unchanged.
Move the daemon and both clients together before submitting Headroom.
This is not a Lojix store migration.

# 0.12.1 to 0.14.0

Pin the paired Horizon 0.19.0 release and canonical ordinary Signal 0.13.0 producer. Their
append-only `RouterUsbParentPowerOn` and `PreferredWiredInternet` Horizon
capabilities travel inside existing deployment messages. The owner contract
schema and generated Rust remain unchanged, including standalone user
environment retirement; clients and the daemon move with the paired producers.

# 0.12.0 to 0.12.1

Pin Horizon 0.17.2 replica-account synchronization validation and matching signal-lojix 0.11.1. Contract schemas and generated Rust remain unchanged; this dependency child stays in the typed Unison archive cohort.

# Upgrades

# 0.11.1 to 0.12.0

`signal-lojix` moves from 0.10.1 (`ba4d4ac9fa0d189e78c912be8bb188b3b529c071`)
to 0.11.0 (`bd5d250f6923c85ee785f0e9bb4b4b8320a67c11`), whose `Response`
gains `DeploymentPhaseObserved.DeploymentPhaseEvent`. None of the types this
contract imports from `signal-lojix` change, and `src/generated/signal.rs` is
byte-identical; the number moves with the ordinary contract so that clients
and daemon take the two together.

# 0.11.0 to 0.11.1

`horizon-lib` moves from 0.17.0 (`187b028a1c1ec6c8926a618a3ca435440d077ae7`)
to 0.17.1 (`e723ce117104557a6eb88555008a68627adae313`), and `signal-lojix`
moves from 0.10.0 (`a6ccf3f4e125f9651bc17b2f54ca8135a8aadbfd`) to 0.10.1
(`ba4d4ac9fa0d189e78c912be8bb188b3b529c071`). Both are revisions with no type
changes: the `isGitServer` gate no longer requires the node's base public keys.
No meta-signal-lojix type changes, and `src/generated/signal.rs` is
byte-identical.

# 0.10.0 to 0.11.0

`horizon-lib` moves from 0.16.0 (`bd52627b24bf553de45eb639571c1127e44e7f1d`)
to 0.17.0 (`187b028a1c1ec6c8926a618a3ca435440d077ae7`), and `signal-lojix`
moves from 0.9.0 (`e192aea5955692946e9bf7643f41be9fb5db15e7`) to 0.10.0
(`a6ccf3f4e125f9651bc17b2f54ca8135a8aadbfd`).
`NodeCapability` gains `GitServer.NoSettings`, appended last:
`NodeCapability.[ … UsbDownlink.{ Ipv4Cidr } GitServer.NoSettings ]`.

Existing records decode unchanged; a cluster definition naming `GitServer` is
carried by any message holding a `HorizonDefinition`
(`ActualizedDeploySubmission` carries `Option<HorizonDefinition>`), so clients
and daemon move together. `signal`, `protos`, `datom-codec` and `ethos-zero`
are unchanged, and `src/generated/signal.rs` is byte-identical.

# 0.9.0 to 0.10.0

`horizon-lib` moves from 0.15.0 (`91abfd754fe09e296bb4de074204885b1e209b0d`)
to 0.16.0 (`bd52627b24bf553de45eb639571c1127e44e7f1d`), and `signal-lojix`
moves from 0.8.0 (`a55516571f7fa58aca92c973738d1788b6bd3604`) to 0.9.0
(`e192aea5955692946e9bf7643f41be9fb5db15e7`).
`NodeCapability::OpenCodeTesting` carries a `UserName`, the server's owner,
where it carried `NoSettings`; `UserCapability` gains `StableCodex`:
`UserCapability.[ AgentStack CodexCandidate StableCodex ]`.

Any message holding a `HorizonDefinition` changes archive layout because a
`NodeCapability` payload changed and a `UserCapability` variant was added;
`ActualizedDeploySubmission` carries `Option<HorizonDefinition>`. Clients and
daemon move together. `signal`, `protos`, `datom-codec` and `ethos-zero` are
unchanged, and `src/generated/signal.rs` is byte-identical.

# 8.0.0 to 0.9.0

The numbering rule changes: the major number is only for a full rewrite, and
the past majors were wrong. A change to a stored or archived layout is a
subversion. This contract is now numbered in the 0.x scheme; 0.9.0 is the next
subversion after 8.0.0, and the next full rewrite is 1.0.0.

`horizon-lib` moves from 0.14.0 (`2e09ebbdc725f64fd9ee102b5758bab85be217e1`)
to 0.15.0 (`91abfd754fe09e296bb4de074204885b1e209b0d`), and `signal-lojix`
moves from 7.0.0 (`0a83f2d6d89b473ce63ff10bf05982df314894ad`) to 0.8.0
(`a55516571f7fa58aca92c973738d1788b6bd3604`). `UserPubKey` gains a fourth
position, `Vector<UserCapability>`, with `UserCapability.[ AgentStack CodexCandidate ]`.

Any message holding a `HorizonDefinition` changes archive layout because
`UserPubKey` gained a position; `ActualizedDeploySubmission` carries
`Option<HorizonDefinition>`. Clients and daemon move together. `signal`,
`protos`, `datom-codec` and `ethos-zero` are unchanged, and
`src/generated/signal.rs` is byte-identical.

# 7.0.0 to 8.0.0

One step onto ethos-zero 16.0.0 and the 0.32.2 substrate:

- `signal` 3.0.2 (`8f9a0deb…`) to 8.0.0 (`f35460de930943ea1a8a972453ccf3a092a655b5`);
- `signal-lojix` 6.0.0 (`cd164896…`) to 7.0.0 (`0a83f2d6d89b473ce63ff10bf05982df314894ad`);
- `horizon-lib` 0.13.0 (`a3ddaf86…`) to 0.14.0 (`2e09ebbdc725f64fd9ee102b5758bab85be217e1`);
- `datom-codec` 0.31.0 (`09e2a9d5…`) to 0.32.2 (`4dff16b4f7412febc3b71aac8b49680cd20988cb`);
- `protos` 0.31.0 (`1febca78…`) to 0.32.2 (`15b41da8f2579e73ead59bc0c2b97529b8ac32d3`);
- `ethos-zero` 10.0.0 (`4bf73cae…`) to 16.0.0 (`c2653dd82adbdb1f1f2f654405c6620e0d06fd58`).

`src/generated/signal.rs` is regenerated (options as `std::option::Option`,
`#[rustfmt::skip]` on every item); no field, variant or archived layout of
this contract changed. What breaks is the trait identity under `datom`: every
type now implements datom-codec 0.32.2's `Datomizable` and `Composing`. Lojix
repins this revision together with signal-lojix 7.0.0, signal 8.0.0,
horizon-lib 0.14.0, datom-codec and protos 0.32.2 in one step; `cargo tree -d`
then shows one datom-codec.

# 6.0.0 to 7.0.0

`horizon-lib` moves from 0.12.0 (`ee8d6f8d27eb6e200504807971ffdd26aaca7ed1`)
to 0.13.0 (`a3ddaf8685b920093a2328b85ba350a04e11477a`), and `signal-lojix`
moves from 5.0.0 (`f7866bf013499503d21491bcdaadaf88ea6c810c`) to 6.0.0
(`cd164896311af9849e2ddf1cdbdd35b5feedcdd1`).

`ActualizedDeploySubmission` carries `Option<HorizonDefinition>`, and the
ordinary contract embeds it too. Horizon 0.13.0 changes its archived layout:
`NodeCapability::TailnetClient` carries a `SecretReference`,
`NodeCapability::TailnetController` carries the certificate authority and the
TLS certificate and key references, `NodeCapability` gains `UsbDownlink`, and
`RouterInterfaces` gains an eighth field, `country_code`.

Breaking: the rkyv archive of every message that can hold a
`HorizonDefinition` changes. Consumers repin and bump. `ethos-zero` and
`datom-codec` are unchanged, and the generated contract is byte-identical.
The contract fixture now carries a router with a country, a tailnet
controller, a tailnet client and a USB downlink.

# 5.1.1 to 6.0.0

`Answer` gains `DeployRefused.RefusedDeploy`, with
`RefusedDeploy.{ DeployRefusalReason DatabaseMarker }` and
`DeployRefusalReason.[ ContinuationBudgetExhausted NoCorrelatedDeployment
DurableWriteFailed ]`. `signal-lojix` moves to 5.0.0
(`4271b5ced31ea02f11f29b602301832e83cfe6c2`).

`RejectedDeploy.{ DeploymentRecord }` names the deployment it rejects, and it
is the only deploy refusal this contract had. Three refusals name no
deployment, because at the moment of refusal there is none to name: the
Nexus's continuation budget ran out, an effect or write completion arrived
with no correlated deployment cursor, or the durable write that would have
produced the record failed. Each of those was previously answered with a
fabricated record or not answered at all. `DeployRefused` is their honest
answer and carries the same `reason + marker` shape the four other meta
refusals (`RejectedPin`, `RejectedUnpin`, `RejectedRetire`, `RejectedTest`)
already carry.

`DeployRejected` is unchanged and keeps its meaning: a refusal that names the
deployment record it rejected.

Breaking: `Answer` gains a variant, so its rkyv archive changes. A client
matching on `Answer` adds the arm; a client that only submits sees nothing new
unless the Nexus refuses uncorrelated.

# 5.1.0 to 5.1.1

A repin only. The producer chain settles on its final heads: `protos` 0.30.1
(`171b21f65337983ab624b7b906397a4f1f92c5a3`), `datom-codec` 0.26.3
(`627db67f2655efd9f786864009955005fd8ab2ad`), `ethos-zero` 8.0.1
(`de3d9928b156f2e1a92d060b7817af201abfdbef`), `signal` 3.0.2
(`8f9a0deb701cebbea518679548df4a795affc918`), `horizon-lib` 0.10.1
(`40d04d2504fee619e9b2b2564b8a769a3a9d6049`), `signal-lojix` 4.1.1
(`5c94485c84d20d5b1496d867a2b40f2d908a02e3`).

No type in this contract changed, and `src/generated/signal.rs` regenerates
byte-identical under ethos-zero 8.0.1 — `build.rs` asserts it on every build.
`Cargo.lock` carries exactly one revision of each of our crates.

Consumers repin the revision and change nothing else.

# 5.0.0 to 5.1.0

`horizon-lib` moves to 0.10.0 (`a56330451934d682ae15612acd49924356ec0205`) and
`signal-lojix` to 4.1.0 (`d0f5c70d437add1df16055dcb760b7ef9a140ef0`). No type
in this crate changed; see horizon-rs UPGRADES.md for the trait rehoming a
consumer must import.

# 3.0.1 to 5.0.0

No type in this crate changed. `DeployTerminal` carries `signal-lojix`'s
`DeploymentRecord`, and that record's `DeploymentFailure` gained a third
field — `Option<FailureEvidence>`, the failed command, its exit code and the
bounded redacted detail it printed. `DeploymentTerminalReason` gained
`EvaluationFailed` and `BuildFailed`.

4.0.0 carried an earlier shape of that field, in which the failed command's
program and arguments were not optional; a stage failing without a subprocess
had nothing honest to put there. The command now sits in its own optional
`FailedCommand` inside the evidence. Pin
`signal-lojix` 4.0.0 (`4dfcc34e1164b125318b29e3f0794e145e94f855`) alongside
this release; see that crate's UPGRADES.md.

# 2.3.0 to 3.0.0

The Signal frame type and its three kinds left this crate. `Signal<T>`,
`Signalizable`, `ByteViewable`, and `Restorable<T>` were defined here, in a
copy byte-identical to the one in every other contract crate. They now live
once, generically, in the `signal` repository, and this crate depends on it.

There is no compatibility path. A consumer changes its imports:

```rust
-use meta_signal_lojix::{ByteViewable, Restorable, Signal, Signalizable, Query, Response};
+use signal::{ByteViewable, Restorable, Signal, Signalizable};
+use meta_signal_lojix::{Query, Response};
```

and adds the dependency:

```toml
signal = { git = "https://github.com/LiGoldragon/signal", rev = "626e407be520a7a12f39b1d06c56ec423f3b3d09" }
```

The behavior is unchanged: the same rkyv bytes, the same validation on
restore. `Signalizable` and `Restorable<T>` are blanket implementations now,
so every contract type has them without the crate writing anything.
