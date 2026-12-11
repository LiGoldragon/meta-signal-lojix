#![allow(
    dead_code,
    non_camel_case_types,
    non_snake_case,
    unused_extern_crates,
    clippy::type_complexity
)]
#[rustfmt::skip]
extern crate alloc;
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
    pub nix_builder_spec_option: core::option::Option<signal_lojix::NixBuilderSpec>,
    pub extra_substituter_vector: alloc::vec::Vec<ExtraSubstituter>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
    pub nix_builder_spec_option: core::option::Option<signal_lojix::NixBuilderSpec>,
    pub extra_substituter_vector: alloc::vec::Vec<ExtraSubstituter>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ActualizedDeploySubmission {
    pub deploy_submission: DeploySubmission,
    pub horizon_definition_option: core::option::Option<horizon_lib::HorizonDefinition>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum ClientQuery {
    Configure(signal_lojix::LojixNexusConfiguration),
    ReverseConfiguration,
    Retire(RetirementRequest),
    Pin(PinRequest),
    Deploy(DeploySubmission),
    Test(TestRequest),
    Unpin(UnpinRequest),
    SetTargetTool(TargetToolSetting),
    ReadTargetTools,
    SetTargetLayout(TargetLayout),
    ReadTargetLayout,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AppliedPin {
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub pin_label: signal_lojix::PinLabel,
    pub first_generation_slot: signal_lojix::GenerationSlot,
    pub second_generation_slot: signal_lojix::GenerationSlot,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum NodeSelection {
    All,
    Nodes(alloc::vec::Vec<signal_lojix::NodeName>),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RejectedTest {
    Marked(MarkedTestRejection),
    CommitSequenceUnreadable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MarkedTestRejection {
    pub test_rejection_reason: TestRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RejectedDeploy {
    pub deployment_record: signal_lojix::DeploymentRecord,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RefusedDeploy {
    Marked(MarkedDeployRefusal),
    CommitSequenceUnreadable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MarkedDeployRefusal {
    pub deploy_refusal_reason: DeployRefusalReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DeployRefusalReason {
    ContinuationBudgetExhausted,
    NoCorrelatedDeployment,
    DurableWriteFailed,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum UnpinRejectionReason {
    GenerationNotPinned,
    PinLabelUnknown,
    InternalError,
    NodeUnknown,
    EnvironmentRetirementInFlight,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct PinRequest {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub pin_label: signal_lojix::PinLabel,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RejectedUnpin {
    Marked(MarkedUnpinRejection),
    CommitSequenceUnreadable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MarkedUnpinRejection {
    pub unpin_rejection_reason: UnpinRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TestRequest {
    Run(TestRun),
    Check(QuickCheck),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RejectedPin {
    Marked(MarkedPinRejection),
    CommitSequenceUnreadable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MarkedPinRejection {
    pub pin_rejection_reason: PinRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UnpinRequest {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub pin_label: signal_lojix::PinLabel,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct ExtraSubstituter {
    pub first_string: alloc::string::String,
    pub second_string: alloc::string::String,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct DeployHandle {
    pub deployment_identifier: signal_lojix::DeploymentIdentifier,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RetirementRequest {
    Generation(GenerationRetirement),
    UserEnvironment(UserEnvironmentRetirement),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct GenerationRetirement {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub generation_identifier: signal_lojix::GenerationIdentifier,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct UserEnvironmentRetirement {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_name: signal_lojix::NodeName,
    pub user_name: signal_lojix::UserName,
    pub deployment_transport: signal_lojix::DeploymentTransport,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum DeploySubmission {
    UserEnvironment(UserEnvironmentDeployment),
    Host(HostDeployment),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct QuickCheck(pub alloc::vec::Vec<signal_lojix::NodeName>);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AcceptedTest {
    pub test_run_identifier: signal_lojix::TestRunIdentifier,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AppliedUnpin {
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub pin_label: signal_lojix::PinLabel,
    pub first_generation_slot: signal_lojix::GenerationSlot,
    pub second_generation_slot: signal_lojix::GenerationSlot,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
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
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum RejectedRetire {
    Marked(MarkedRetireRejection),
    CommitSequenceUnreadable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct MarkedRetireRejection {
    pub retire_rejection_reason: RetireRejectionReason,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct AppliedRetire {
    pub generation_identifier: signal_lojix::GenerationIdentifier,
    pub generation_slot: signal_lojix::GenerationSlot,
    pub database_marker: signal_lojix::DatabaseMarker,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TestRun {
    pub cluster_name: signal_lojix::ClusterName,
    pub node_selection: NodeSelection,
    pub host_selection: signal_lojix::HostSelection,
    pub test_execution_profile: signal_lojix::TestExecutionProfile,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct LoginctlPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SystemdRunPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct BashPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct SystemctlPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct RunuserPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct NixEnvPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TargetToolSetting {
    Loginctl(LoginctlPath),
    SystemdRun(SystemdRunPath),
    Bash(BashPath),
    Systemctl(SystemctlPath),
    Runuser(RunuserPath),
    NixEnv(NixEnvPath),
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TargetTools {
    pub loginctl_path_option: core::option::Option<LoginctlPath>,
    pub systemd_run_path_option: core::option::Option<SystemdRunPath>,
    pub bash_path_option: core::option::Option<BashPath>,
    pub systemctl_path_option: core::option::Option<SystemctlPath>,
    pub runuser_path_option: core::option::Option<RunuserPath>,
    pub nix_env_path_option: core::option::Option<NixEnvPath>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TargetToolsRejectionReason {
    StoreUnwritable,
    StoreUnreadable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct HomeActivationsPath(pub alloc::string::String);
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub struct TargetLayout {
    pub home_activations_path_option: core::option::Option<HomeActivationsPath>,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum TargetLayoutRejectionReason {
    StoreUnwritable,
    StoreUnreadable,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Input {
    Configure(signal_lojix::LojixNexusConfiguration),
    ReverseConfiguration,
    Retire(RetirementRequest),
    Pin(PinRequest),
    Deploy(ActualizedDeploySubmission),
    Test(TestRequest),
    Unpin(UnpinRequest),
    SetTargetTool(TargetToolSetting),
    ReadTargetTools,
    SetTargetLayout(TargetLayout),
    ReadTargetLayout,
}
#[rustfmt::skip]
#[derive(rkyv::Archive, rkyv::Serialize, rkyv::Deserialize, Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "datom",
    derive(datom_codec::Datomizable, datom_codec::Compositional)
)]
pub enum Output {
    Configured(signal_lojix::ConfigurationReceipt),
    ConfigurationReversed(signal_lojix::ConfigurationReceipt),
    Retired(AppliedRetire),
    Pinned(AppliedPin),
    DeployAccepted(DeployHandle),
    Tested(AcceptedTest),
    Unpinned(AppliedUnpin),
    TargetToolSet(TargetTools),
    TargetToolsRead(TargetTools),
    TargetLayoutSet(TargetLayout),
    TargetLayoutRead(TargetLayout),
    ConfigurationRejected(signal_lojix::ConfigurationRejection),
    PinRejected(RejectedPin),
    DeployRejected(RejectedDeploy),
    DeployRefused(RefusedDeploy),
    TestRejected(RejectedTest),
    UnpinRejected(RejectedUnpin),
    DeployTerminal(signal_lojix::DeploymentRecord),
    RetireRejected(RejectedRetire),
    TargetToolsRejected(TargetToolsRejectionReason),
    TargetLayoutRejected(TargetLayoutRejectionReason),
}
#[rustfmt::skip]
#[allow(clippy::result_large_err, clippy::ptr_arg, clippy::borrowed_box)]
pub trait Answering {
    fn configure(
        &self,
        lojix_nexus_configuration: &signal_lojix::LojixNexusConfiguration,
    ) -> core::result::Result<signal_lojix::ConfigurationReceipt, Output>;
    fn reverse_configuration(
        &self,
    ) -> core::result::Result<signal_lojix::ConfigurationReceipt, Output>;
    fn retire(
        &self,
        retirement_request: &RetirementRequest,
    ) -> core::result::Result<AppliedRetire, Output>;
    fn pin(&self, pin_request: &PinRequest) -> core::result::Result<AppliedPin, Output>;
    fn deploy(
        &self,
        actualized_deploy_submission: &ActualizedDeploySubmission,
    ) -> core::result::Result<DeployHandle, Output>;
    fn test(
        &self,
        test_request: &TestRequest,
    ) -> core::result::Result<AcceptedTest, Output>;
    fn unpin(
        &self,
        unpin_request: &UnpinRequest,
    ) -> core::result::Result<AppliedUnpin, Output>;
    fn set_target_tool(
        &self,
        target_tool_setting: &TargetToolSetting,
    ) -> core::result::Result<TargetTools, Output>;
    fn read_target_tools(&self) -> core::result::Result<TargetTools, Output>;
    fn set_target_layout(
        &self,
        target_layout: &TargetLayout,
    ) -> core::result::Result<TargetLayout, Output>;
    fn read_target_layout(&self) -> core::result::Result<TargetLayout, Output>;
}
#[rustfmt::skip]
pub trait Answerable {
    type Answer;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Self::Answer;
}
#[rustfmt::skip]
impl Answerable for Input {
    type Answer = Output;
    fn answer<Nexus: Answering>(&self, nexus: &Nexus) -> Output {
        match self {
            Input::Configure(carried) => {
                nexus
                    .configure(carried)
                    .map_or_else(|refusal| refusal, Output::Configured)
            }
            Input::ReverseConfiguration => {
                nexus
                    .reverse_configuration()
                    .map_or_else(|refusal| refusal, Output::ConfigurationReversed)
            }
            Input::Retire(carried) => {
                nexus.retire(carried).map_or_else(|refusal| refusal, Output::Retired)
            }
            Input::Pin(carried) => {
                nexus.pin(carried).map_or_else(|refusal| refusal, Output::Pinned)
            }
            Input::Deploy(carried) => {
                nexus
                    .deploy(carried)
                    .map_or_else(|refusal| refusal, Output::DeployAccepted)
            }
            Input::Test(carried) => {
                nexus.test(carried).map_or_else(|refusal| refusal, Output::Tested)
            }
            Input::Unpin(carried) => {
                nexus.unpin(carried).map_or_else(|refusal| refusal, Output::Unpinned)
            }
            Input::SetTargetTool(carried) => {
                nexus
                    .set_target_tool(carried)
                    .map_or_else(|refusal| refusal, Output::TargetToolSet)
            }
            Input::ReadTargetTools => {
                nexus
                    .read_target_tools()
                    .map_or_else(|refusal| refusal, Output::TargetToolsRead)
            }
            Input::SetTargetLayout(carried) => {
                nexus
                    .set_target_layout(carried)
                    .map_or_else(|refusal| refusal, Output::TargetLayoutSet)
            }
            Input::ReadTargetLayout => {
                nexus
                    .read_target_layout()
                    .map_or_else(|refusal| refusal, Output::TargetLayoutRead)
            }
        }
    }
}
