#![allow(dead_code, non_camel_case_types, non_snake_case)]
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct UserEnvironmentDeployment {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub user_name: signal_lojix::UserName,
    pub proposal_source: signal_lojix::ProposalSource,
    pub secrets_input: signal_lojix::SecretsInput,
    pub flake_reference: signal_lojix::FlakeReference,
    pub deployment_transport: signal_lojix::DeploymentTransport,
    pub deployment_input_mode: signal_lojix::DeploymentInputMode,
    pub deployment_output_selector: signal_lojix::DeploymentOutputSelector,
    pub activation_backend: signal_lojix::ActivationBackend,
    pub user_environment_action: signal_lojix::UserEnvironmentAction,
    pub source_revision_policy: signal_lojix::SourceRevisionPolicy,
    pub nix_builder_spec_option: std::option::Option<signal_lojix::NixBuilderSpec>,
    pub extra_substituter_vector: std::vec::Vec<ExtraSubstituter>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HostDeployment {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub host_composition: signal_lojix::HostComposition,
    pub proposal_source: signal_lojix::ProposalSource,
    pub secrets_input: signal_lojix::SecretsInput,
    pub flake_reference: signal_lojix::FlakeReference,
    pub deployment_transport: signal_lojix::DeploymentTransport,
    pub deployment_input_mode: signal_lojix::DeploymentInputMode,
    pub deployment_output_selector: signal_lojix::DeploymentOutputSelector,
    pub activation_backend: signal_lojix::ActivationBackend,
    pub host_deploy_action: signal_lojix::HostDeployAction,
    pub source_revision_policy: signal_lojix::SourceRevisionPolicy,
    pub nix_builder_spec_option: std::option::Option<signal_lojix::NixBuilderSpec>,
    pub extra_substituter_vector: std::vec::Vec<ExtraSubstituter>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ActualizedDeploySubmission {
    pub deploy_submission: DeploySubmission,
    pub horizon_definition_option: std::option::Option<horizon_lib::HorizonDefinition>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ClientQuery {
    Configure(signal_lojix::LojixNexusConfiguration),
    ReverseConfiguration,
    Retire(RetirementRequest),
    Pin(PinRequest),
    Deploy(DeploySubmission),
    Test(TestRequest),
    Unpin(UnpinRequest),
    Archive(ArchiveRequest),
    Reconcile(ReconcileRequest),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AppliedPin {
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub pin_label: signal_lojix::PinLabel,
    pub first_generation_slot: signal_lojix::GenerationSlot,
    pub second_generation_slot: signal_lojix::GenerationSlot,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum PinRejectionReason {
    PinSlotExhausted,
    InternalError,
    NodeUnknown,
    PinLabelInUse,
    GenerationUnknown,
    EnvironmentRetirementInFlight,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum NodeSelection {
    All,
    Nodes(std::vec::Vec<signal_lojix::NodeName>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum RetireRejectionReason {
    NodeUnknown,
    GenerationUnknown,
    GenerationPinned,
    InternalError,
    GenerationActive,
    EnvironmentRetirementInFlight,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RejectedTest {
    pub test_rejection_reason: TestRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RejectedDeploy {
    pub deployment_record: signal_lojix::DeploymentRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RefusedDeploy {
    pub deploy_refusal_reason: DeployRefusalReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum DeployRefusalReason {
    ContinuationBudgetExhausted,
    NoCorrelatedDeployment,
    DurableWriteFailed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum UnpinRejectionReason {
    GenerationNotPinned,
    PinLabelUnknown,
    InternalError,
    NodeUnknown,
    EnvironmentRetirementInFlight,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct PinRequest {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub pin_label: signal_lojix::PinLabel,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RejectedUnpin {
    pub unpin_rejection_reason: UnpinRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum TestRequest {
    Run(TestRun),
    Check(QuickCheck),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RejectedPin {
    pub pin_rejection_reason: PinRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct UnpinRequest {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub pin_label: signal_lojix::PinLabel,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ExtraSubstituter {
    pub first_string: String,
    pub second_string: String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct DeployHandle {
    pub deployment_identifier: signal_lojix::DeploymentIdentifier,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum RetirementRequest {
    Generation(GenerationRetirement),
    UserEnvironment(UserEnvironmentRetirement),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct GenerationRetirement {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub generation_identifier: signal_lojix::GenerationIdentifier,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct UserEnvironmentRetirement {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub user_name: signal_lojix::UserName,
    pub deployment_transport: signal_lojix::DeploymentTransport,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum DeploySubmission {
    UserEnvironment(UserEnvironmentDeployment),
    Host(HostDeployment),
}
#[rustfmt::skip]
pub type QuickCheck = std::vec::Vec<signal_lojix::NodeName>;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AcceptedTest {
    pub test_run_identifier: signal_lojix::TestRunIdentifier,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AppliedUnpin {
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub pin_label: signal_lojix::PinLabel,
    pub first_generation_slot: signal_lojix::GenerationSlot,
    pub second_generation_slot: signal_lojix::GenerationSlot,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum TestRejectionReason {
    SubstrateUnavailable,
    NoTestDefaults,
    ClusterUnknown,
    HostDeclaresNoVmHost,
    LiveNotYetEnabled,
    NodeUnknown,
    VmHostNotDeclaredForNode,
    InternalError,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RejectedRetire {
    pub retire_rejection_reason: RetireRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AppliedRetire {
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub generation_slot: signal_lojix::GenerationSlot,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct TestRun {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_selection: NodeSelection,
    pub host_selection: signal_lojix::HostSelection,
    pub test_execution_profile: signal_lojix::TestExecutionProfile,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ArchiveRequest {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub deployment_identifier: signal_lojix::DeploymentIdentifier,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AppliedArchive {
    pub deployment_record: signal_lojix::DeploymentRecord,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RejectedArchive {
    pub archive_rejection_reason: ArchiveRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ArchiveRejectionReason {
    NodeUnknown,
    DeploymentUnknown,
    NodeMismatch,
    AlreadyTerminal,
    NoDurableJob,
    NotSameHostActivation,
    ActivationUnitHeld,
    ActivationUnitUnreadable,
    InternalError,
    DeploymentPipelineRunning,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct ReconcileRequest {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub deployment_identifier: signal_lojix::DeploymentIdentifier,
    pub closure_path: signal_lojix::ClosurePath,
    pub deployment_transport: signal_lojix::DeploymentTransport,
    pub node_observation_source: NodeObservationSource,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct NodeObservationSource {
    pub running_system_link: RunningSystemLink,
    pub system_profile_link: SystemProfileLink,
    pub boot_loader_directory: BootLoaderDirectory,
    pub firmware_variable_directory: FirmwareVariableDirectory,
    pub home_link_vector: std::vec::Vec<HomeLink>,
}
#[rustfmt::skip]
pub type RunningSystemLink = String;
#[rustfmt::skip]
pub type SystemProfileLink = String;
#[rustfmt::skip]
pub type BootLoaderDirectory = String;
#[rustfmt::skip]
pub type FirmwareVariableDirectory = String;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HomeLink {
    pub user_name: signal_lojix::UserName,
    pub home_link_path: HomeLinkPath,
}
#[rustfmt::skip]
pub type HomeLinkPath = String;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct AppliedReconciliation {
    pub deployment_record: signal_lojix::DeploymentRecord,
    pub generation: signal_lojix::Generation,
    pub node_observation: NodeObservation,
    pub generation_identifier_vector: std::vec::Vec<signal_lojix::GenerationIdentifier>,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct RejectedReconciliation {
    pub reconcile_rejection_reason: ReconcileRejectionReason,
    pub node_observation_option: std::option::Option<NodeObservation>,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum ReconcileRejectionReason {
    NodeUnknown,
    DeploymentUnknown,
    NodeMismatch,
    NotLiveActivation,
    GenerationRecorded,
    DeploymentInFlight,
    ObservationSourceInvalid,
    NodeUnreadable,
    ClosureNotLive,
    InternalError,
    ClosureUnbound,
    DeploymentSuperseded,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct NodeObservation {
    pub running_system: RunningSystem,
    pub system_profile: SystemProfile,
    pub boot_selection: BootSelection,
    pub home_observation_vector: std::vec::Vec<HomeObservation>,
}
#[rustfmt::skip]
pub type RunningSystem = LinkReading;
#[rustfmt::skip]
pub type SystemProfile = LinkReading;
#[rustfmt::skip]
pub type SelectedSystem = LinkReading;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum LinkReading {
    Closure,
    Other(ObservedPath),
    Unreadable(ObservationFailure),
}
#[rustfmt::skip]
pub type ObservedPath = String;
#[rustfmt::skip]
pub type ObservationFailure = String;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct BootSelection {
    pub loader_default_entry_option: std::option::Option<LoaderDefaultEntry>,
    pub firmware_default_entry_option: std::option::Option<FirmwareDefaultEntry>,
    pub firmware_one_shot_entry_option: std::option::Option<FirmwareOneShotEntry>,
    pub selected_system: SelectedSystem,
}
#[rustfmt::skip]
pub type LoaderDefaultEntry = String;
#[rustfmt::skip]
pub type FirmwareDefaultEntry = String;
#[rustfmt::skip]
pub type FirmwareOneShotEntry = String;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub struct HomeObservation {
    pub user_name: signal_lojix::UserName,
    pub home_reading: HomeReading,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum HomeReading {
    Embedded(ObservedPath),
    NotEmbedded(ObservedPath),
    Unreadable(ObservationFailure),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Query {
    Configure(signal_lojix::LojixNexusConfiguration),
    ReverseConfiguration,
    Retire(RetirementRequest),
    Pin(PinRequest),
    Deploy(ActualizedDeploySubmission),
    Test(TestRequest),
    Unpin(UnpinRequest),
    Archive(ArchiveRequest),
    Reconcile(ReconcileRequest),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "datom", derive(datom_codec::Datomizable, datom_codec::Composing))]
pub enum Response {
    Configured(signal_lojix::ConfigurationReceipt),
    ConfigurationRejected(signal_lojix::ConfigurationRejection),
    ConfigurationReversed(signal_lojix::ConfigurationReceipt),
    PinRejected(RejectedPin),
    DeployRejected(RejectedDeploy),
    DeployRefused(RefusedDeploy),
    DeployAccepted(DeployHandle),
    TestRejected(RejectedTest),
    Unpinned(AppliedUnpin),
    Tested(AcceptedTest),
    UnpinRejected(RejectedUnpin),
    DeployTerminal(signal_lojix::DeploymentRecord),
    Pinned(AppliedPin),
    RetireRejected(RejectedRetire),
    Retired(AppliedRetire),
    Archived(AppliedArchive),
    ArchiveRejected(RejectedArchive),
    Reconciled(AppliedReconciliation),
    ReconcileRejected(RejectedReconciliation),
}
