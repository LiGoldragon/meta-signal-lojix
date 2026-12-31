# meta-signal-lojix

The privileged Signal contract for the Lojix deployment Nexus. The authored
contract is `ethos/signal.ethos`; Ethos Zero generates its `Input`, `Output`,
and named payload types and the build rejects stale generated Rust.

The default crate provides portable rkyv `Signal<T>` bytes without Datom. The
optional `datom` feature enables the final text chain for the privileged CLI.
Transport framing and authorization remain runtime responsibilities.

`Archive.{ ClusterName NodeName DeploymentIdentifier }` asks the daemon to
settle a deployment; it answers
`Archived.{ DeploymentRecord DatabaseMarker }` or
`ArchiveRejected.Marked.{ ArchiveRejectionReason DatabaseMarker }`. The reason
`DeploymentPipelineRunning` says a pipeline of the daemon's own process is
still running that deployment. `NodeUnreachable` says the target could not
be reached to read its retained activation unit; that deployment is still held.
