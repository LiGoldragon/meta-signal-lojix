# 0.14.11 — Horizon proposal text

`DeployProposal` carries the host deployment and the exact Horizon Datom
document for the owner to validate and retain. Its variant follows the
existing queries. The previous `Deploy` archive layout and the authored
client-side deploy request are unchanged.

# 0.14.9 to 0.14.10

`Deploy.UserEnvironment` is removed. Its archive tag and payload width
remain reserved so existing `Deploy.Host` archives and Datom text keep
their format. A request using either reserved deploy tag is refused before
admission; `DeployRefusalReason` gains the appended `UnsupportedDeployAction`.
Historical deployment records and `Retire.UserEnvironment` are unchanged.
Move the daemon and owner clients together. This is not a store migration.

# 0.14.8 to 0.14.9

`ReconcileRejectionReason` gains two reasons, appended last so every
discriminant stays: `ClosureUnbound`, Lojix holds nothing binding the request's
closure to the deployment, neither a failed receipt naming the switch of that
closure nor a recorded generation of it; and `DeploymentSuperseded`, a later
deployment of the node activates, admitted before the read or during it. The
fourth reason, `NotFailedLiveActivation`, is renamed `NotLiveActivation`, at
the same place: a Reconcile now also takes a host `ActivateNow` that
succeeded, whose generation is recorded Current, and ends the BootPendings
staged before it that its node's boot loader no longer selects; it refuses any
other deployment. The binary encoding is unchanged; the text of that reason is
not. The Horizon and ordinary Signal pins are unchanged. Move the daemon and
both clients together. This is not a Lojix store migration.

# 0.14.7 to 0.14.8

The owner contract gains one request and two replies, each appended last so
every existing discriminant stays. `Reconcile.ReconcileRequest` (also in
`ClientQuery`) carries `ReconcileRequest.{ ClusterName NodeName
DeploymentIdentifier ClosurePath DeploymentTransport NodeObservationSource }`,
where `NodeObservationSource.{ RunningSystemLink SystemProfileLink
BootLoaderDirectory FirmwareVariableDirectory Vector<HomeLink> }` names what
the daemon reads on the node and `HomeLink.{ UserName HomeLinkPath }` one home
link per user: `lojix-meta 'Reconcile.{ goldragon ouranos 1075
/nix/store/04s8ri8h4nvx9ny1k75yfz5zqh1l1ad0-nixos-system-ouranos-27.05.20261201.c555305
{ ssh-ng://root@ouranos.goldragon.criome root@ouranos.goldragon.criome }
{ /run/current-system /nix/var/nix/profiles/system /boot/loader
/sys/firmware/efi/efivars [ { li
/home/li/.local/state/home-manager/gcroots/current-home } ] } }'`.
The daemon answers `Reconciled.AppliedReconciliation`,
`AppliedReconciliation.{ DeploymentRecord Generation NodeObservation
Vector<GenerationIdentifier> DatabaseMarker }` with the deployment record, the
generation recorded for the live closure, what was observed on the node and the
generation identifiers demoted by it, or `ReconcileRejected.RejectedReconciliation`,
`RejectedReconciliation.{ ReconcileRejectionReason Option<NodeObservation>
DatabaseMarker }`, the reason one of `NodeUnknown`, `DeploymentUnknown`,
`NodeMismatch`, `NotFailedLiveActivation`, `GenerationRecorded`,
`DeploymentInFlight`, `ObservationSourceInvalid`, `NodeUnreadable`,
`ClosureNotLive` and `InternalError`; the observation is `Some` whenever
the node was read before the refusal, as it always is for `NodeUnreadable`
and `ClosureNotLive`, and `None` otherwise.
`NodeObservation.{ RunningSystem SystemProfile BootSelection
Vector<HomeObservation> }` holds `LinkReading.[ Closure Other.ObservedPath
Unreadable.ObservationFailure ]` at the running system, the system profile and
the boot selection, and `HomeObservation.{ UserName HomeReading }` with
`HomeReading.[ Embedded.ObservedPath NotEmbedded.ObservedPath
Unreadable.ObservationFailure ]` per user. The Horizon and ordinary Signal pins
are unchanged. Move the daemon and both clients together before sending
`Reconcile`. This is not a Lojix store migration.

# 0.14.6 to 0.14.7

The owner contract gains one request and two replies, each appended last so
every existing discriminant stays. `Archive.ArchiveRequest` (also in
`ClientQuery`) carries `ArchiveRequest.{ ClusterName NodeName
DeploymentIdentifier }`: `lojix-meta 'Archive.{ goldragon ouranos 779 }'`.
The daemon answers `Archived.AppliedArchive`, `AppliedArchive.{
DeploymentRecord DatabaseMarker }` with the record as archived, its terminal
included, or `ArchiveRejected.RejectedArchive`, `RejectedArchive.{
ArchiveRejectionReason DatabaseMarker }`, the reason one of `NodeUnknown`,
`DeploymentUnknown`, `NodeMismatch`, `AlreadyTerminal`, `NoDurableJob`,
`NotSameHostActivation`, `ActivationUnitHeld`, `ActivationUnitUnreadable`,
`InternalError` and, appended last, `DeploymentPipelineRunning` (a pipeline
of the daemon's own process is still running that deployment). The Horizon and ordinary Signal pins are unchanged.
Move the daemon and both clients together before sending `Archive`. This is
not a Lojix store migration.

# 0.14.6 — Horizon 0.23.3 on the 0.14.2 contract

The owner operations are unchanged. The Horizon type and ordinary
contract pins agree with the Lojix daemon and clients.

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
