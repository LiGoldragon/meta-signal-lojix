use meta_signal_lojix::{
    Input, MarkedDeployRefusal, MarkedPinRejection, MarkedRetireRejection, MarkedTestRejection,
    MarkedUnpinRejection, Output, PinRejectionReason, PinRequest, RejectedPin,
};
use signal::{ByteViewable, Restorable, Signal, Signalizable};
use signal_lojix::DatabaseMarker;

fn configuration() -> signal_lojix::LojixNexusConfiguration {
    signal_lojix::LojixNexusConfiguration {
        ordinary_socket_path: signal_lojix::OrdinarySocketPath("/run/lojix/ordinary.sock".into()),
        ordinary_socket_mode: signal_lojix::OrdinarySocketMode(0o660),
        owner_socket_path: signal_lojix::OwnerSocketPath("/run/lojix/meta.sock".into()),
        owner_socket_mode: signal_lojix::OwnerSocketMode(0o600),
        state_directory_path: signal_lojix::StateDirectoryPath("/var/lib/lojix".into()),
        daemon_host: signal_lojix::DaemonHost("deployment.host".into()),
        test_defaults_choice: signal_lojix::TestDefaultsChoice::NoTestDefaults,
    }
}

fn pin_query() -> Input {
    Input::Pin(PinRequest {
        cluster_name: signal_lojix::ClusterName("production.eu".into()),
        node_name: signal_lojix::NodeName(".state/cache".into()),
        generation_identifier: signal_lojix::GenerationIdentifier(11),
        pin_label: signal_lojix::PinLabel("release.candidate".into()),
    })
}

fn user_environment_retirement_query() -> Input {
    Input::Retire(meta_signal_lojix::RetirementRequest::UserEnvironment(
        meta_signal_lojix::UserEnvironmentRetirement {
            cluster_name: signal_lojix::ClusterName("fixture-cluster".into()),
            node_name: signal_lojix::NodeName("fixture-node".into()),
            user_name: signal_lojix::UserName("ada".into()),
            deployment_transport: signal_lojix::DeploymentTransport {
                nix_store_uri: signal_lojix::NixStoreUri("ssh-ng://copy.invalid".into()),
                ssh_destination: signal_lojix::SshDestination("root@target.invalid".into()),
            },
        },
    ))
}

fn deployment_with_secret_reference() -> Input {
    Input::Deploy(meta_signal_lojix::ActualizedDeployment {
        host_deployment: meta_signal_lojix::HostDeployment {
            cluster_name: signal_lojix::ClusterName("production.eu".into()),
            node_name: signal_lojix::NodeName("node-a".into()),
            host_composition: signal_lojix::HostComposition::BaseHost,
            proposal_source: signal_lojix::ProposalSource("proposal.datom".into()),
            secrets_input: signal_lojix::SecretsInput::SecretsDirectory(
                signal_lojix::SecretsDirectory("fixture-secret-directory".into()),
            ),
            flake_reference: signal_lojix::FlakeReference("github:example/system".into()),
            deployment_transport: signal_lojix::DeploymentTransport {
                nix_store_uri: signal_lojix::NixStoreUri("ssh-ng://builder.invalid".into()),
                ssh_destination: signal_lojix::SshDestination("root@node.invalid".into()),
            },
            deployment_input_mode: signal_lojix::DeploymentInputMode::Horizon,
            deployment_output_selector: signal_lojix::DeploymentOutputSelector {
                flake_attribute: signal_lojix::FlakeAttribute(
                    "nixosConfigurations.node.config.system.build.toplevel".into(),
                ),
            },
            host_deploy_action: signal_lojix::HostDeployAction::Realize,
            source_revision_policy: signal_lojix::SourceRevisionPolicy::ResolveAndRecord,
            nix_builder_spec_option: None,
            extra_substituter_vector: vec![],
        },
        authored_horizon_definition_option: Some(minimal_horizon_definition().into()),
    })
}

fn minimal_horizon_definition() -> horizon_lib::HorizonDefinition {
    horizon_lib::HorizonDefinition {
        horizon_configuration: horizon_lib::HorizonConfiguration {
            generic_nodes: horizon_lib::GenericNodes(vec![horizon_lib::NodeDefinition {
                node_name: horizon_lib::NodeName("opencode-test".into()),
                node_variant: horizon_lib::NodeVariant::Live(horizon_lib::LiveDefinition {}),
                first_magnitude: horizon_lib::Magnitude::Min,
                second_magnitude: horizon_lib::Magnitude::Min,
                machine_definition: horizon_lib::MachineDefinition::Metal(
                    horizon_lib::Metal_Data {
                        architecture: horizon_lib::Architecture::X86_64,
                        hardware: horizon_lib::Hardware {
                            integer: 1,
                            model_name_option: None,
                            first_integer_option: None,
                            second_integer_option: None,
                            location_option: None,
                        },
                    },
                ),
                node_environment: horizon_lib::NodeEnvironment {
                    keyboard: horizon_lib::Keyboard::Qwerty,
                    compressed_swap_option: None,
                },
                node_network: horizon_lib::NodeNetwork {
                    link_local_ip_vector: vec![],
                    node_ip_option: None,
                    wireguard_pub_key_option: None,
                    wireguard_proxy_vector: vec![],
                    router_interfaces_option: Some(horizon_lib::RouterInterfaces {
                        first_interface: horizon_lib::Interface("enp1s0".into()),
                        second_interface: horizon_lib::Interface("wlp2s0".into()),
                        wlan_band: horizon_lib::WlanBand::FiveG,
                        integer: 36,
                        wlan_standard: horizon_lib::WlanStandard::Wifi6,
                        secret_reference_option: Some(horizon_lib::SecretReference {
                            secret_name: horizon_lib::SecretName("router-wifi-password".into()),
                        }),
                        backup_wireless_option: None,
                        country_code: horizon_lib::CountryCode("MX".into()),
                    }),
                },
                node_keys: horizon_lib::NodeKeys {
                    ssh_pub_key: horizon_lib::SshPubKey("ssh-ed25519 AAAAfixture".into()),
                    nix_pub_key_option: None,
                    yggdrasil_key_option: None,
                },
                boolean_option: None,
                capabilities: horizon_lib::Capabilities(vec![
                    horizon_lib::NodeCapability::OpenCodeTesting(horizon_lib::UserName(
                        "li".into(),
                    )),
                    horizon_lib::NodeCapability::Router(horizon_lib::NoSettings {}),
                    horizon_lib::NodeCapability::TailnetController(
                        horizon_lib::TailnetController_Data {
                            certificate_authority_option: Some(horizon_lib::CertificateAuthority(
                                "-----BEGIN CERTIFICATE-----fixture".into(),
                            )),
                            tls_certificate_reference: horizon_lib::TlsCertificateReference {
                                secret_name: horizon_lib::SecretName(
                                    "headscale-tls-certificate".into(),
                                ),
                            },
                            tls_key_reference: horizon_lib::TlsKeyReference {
                                secret_name: horizon_lib::SecretName("headscale-tls-key".into()),
                            },
                        },
                    ),
                    horizon_lib::NodeCapability::TailnetClient(horizon_lib::SecretReference {
                        secret_name: horizon_lib::SecretName("tailnet-preauth-key".into()),
                    }),
                    horizon_lib::NodeCapability::UsbDownlink(horizon_lib::UsbDownlink_Data {
                        ipv4_cidr: horizon_lib::Ipv4Cidr("10.47.0.1/24".into()),
                    }),
                ]),
                fixed_location_option: None,
            }]),
            domain_configuration: horizon_lib::DomainConfiguration {
                string: "internal.invalid".into(),
                domain_name_vector: vec![],
            },
            media_center_configuration_option: None,
            home_root_option: None,
        },
        cluster_definition: horizon_lib::ClusterDefinition {
            cluster_name: horizon_lib::ClusterName("production.eu".into()),
            cluster_nodes: horizon_lib::ClusterNodes(vec![]),
            generic_node_names: horizon_lib::GenericNodeNames(vec![]),
            users: horizon_lib::Users(vec![]),
            domains: horizon_lib::Domains(vec![]),
            cluster_trust: horizon_lib::ClusterTrust {
                magnitude: horizon_lib::Magnitude::Zero,
                cluster_trust_entry_vector: vec![],
                node_trust_entry_vector: vec![],
                user_trust_entry_vector: vec![],
            },
            home_root_option: None,
        },
    }
}

#[cfg(feature = "datom")]
fn gold_horizon_definition_with_decimal_location() -> horizon_lib::HorizonDefinition {
    use datom_codec::Decimal;

    let mut definition = minimal_horizon_definition();
    let node = definition
        .horizon_configuration
        .generic_nodes
        .0
        .first_mut()
        .expect("OpenCodeTesting fixture node");
    node.fixed_location_option = Some(horizon_lib::FixedLocation {
        first_decimal: Decimal::try_from(19.4326).expect("finite latitude"),
        second_decimal: Decimal::try_from(-99.1332).expect("finite longitude"),
        third_decimal: Decimal::try_from(2_240.0).expect("finite altitude"),
        fourth_decimal: Decimal::try_from(3.5).expect("finite accuracy"),
    });
    definition
}

#[test]
fn peer_bytes_restore_typed_query_and_response() {
    let query = pin_query();
    let sent = query.signalize().expect("signalize query");
    assert!(!sent.bytes().is_empty());
    let received = Signal::<Input>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore query"), query);

    let response = Output::PinRejected(RejectedPin::Marked(MarkedPinRejection {
        pin_rejection_reason: PinRejectionReason::PinLabelInUse,
        database_marker: DatabaseMarker {
            commit_sequence: signal_lojix::CommitSequence(7),
            state_digest: signal_lojix::StateDigest(13),
        },
    }));
    let sent = response.signalize().expect("signalize response");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore response"), response);
}

#[test]
fn target_tool_operations_preserve_unusual_paths_and_absent_tools() {
    let input = Input::SetTargetTool(meta_signal_lojix::TargetToolSetting::Bash(
        meta_signal_lojix::BashPath("/srv/lojix tools/bash\n--fixture".into()),
    ));
    let bytes = input.signalize().expect("signalize target-tool input");
    assert_eq!(
        Signal::<Input>::from(bytes.bytes().to_vec())
            .restore()
            .unwrap(),
        input
    );

    let output = Output::TargetToolsRead(meta_signal_lojix::TargetTools {
        systemd_run_path_option: Some(meta_signal_lojix::SystemdRunPath(
            "/opt/custom/systemd-run".into(),
        )),
        bash_path_option: None,
        systemctl_path_option: None,
        runuser_path_option: None,
        nix_env_path_option: None,
    });
    let bytes = output.signalize().expect("signalize target-tool output");
    assert_eq!(
        Signal::<Output>::from(bytes.bytes().to_vec())
            .restore()
            .unwrap(),
        output
    );
}

#[test]
fn user_environment_retirement_request_crosses_fresh_peer_bytes() {
    let query = user_environment_retirement_query();
    let sent = query
        .signalize()
        .expect("signalize user-environment retirement");
    let received = Signal::<Input>::from(sent.bytes().to_vec());
    assert_eq!(
        received
            .restore()
            .expect("restore user-environment retirement"),
        query
    );
}

#[test]
fn peer_bytes_preserve_nonempty_secret_reference() {
    let query = deployment_with_secret_reference();
    let sent = query.signalize().expect("signalize deployment query");
    let received = Signal::<Input>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore deployment query"), query);
}

#[cfg(feature = "datom")]
#[test]
fn retired_deploy_datom_spelling_is_not_accepted() {
    use datom_codec::{Actualizing, Budget, Potential};
    use meta_signal_lojix::ClientQuery;
    use protos::ReaderBudget;

    let compose = |text: &str| {
        Potential::<ClientQuery>::from(text.to_owned()).actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096_usize).unwrap(),
            depth: 0,
            maximum_depth: 256,
        })
    };
    let retired = "Deploy.UserEnvironment.{ production.eu node-a fixture-user proposal.datom NoSecrets github:example/system { ssh-ng://builder.invalid root@node.invalid } Horizon { checks.fixture } HomeManagerNixProfileV1 ActivateNow ResolveAndRecord None [] }";
    assert!(compose(retired).is_err());
    assert!(compose("Deploy.ReservedDeploy.{}").is_err());
    assert!(compose("SetTargetTool.Loginctl./bin/loginctl").is_err());
}

#[cfg(feature = "datom")]
#[test]
fn peer_bytes_restore_gold_opencode_testing_decimal_location() {
    assert_deployment_crosses_archive_and_datom(gold_horizon_definition_with_decimal_location());
}

#[cfg(feature = "datom")]
#[test]
fn user_capabilities_microphone_setters_and_local_mounts_cross_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition.cluster_definition.home_root_option =
        Some(horizon_lib::HomeRoot("/fixture/homes".into()));
    definition.cluster_definition.users = horizon_lib::Users(vec![horizon_lib::UserDefinition {
        user_name: horizon_lib::UserName("li".into()),
        user_role: horizon_lib::UserRole::Code,
        magnitude: horizon_lib::Magnitude::Max,
        keyboard: horizon_lib::Keyboard::Colemak,
        style: horizon_lib::Style::Emacs,
        github_id_option: Some(horizon_lib::GithubId("li".into())),
        boolean_option: Some(true),
        user_pub_key_vector: vec![horizon_lib::UserPubKey {
            node_name: horizon_lib::NodeName("opencode-test".into()),
            ssh_pub_key: horizon_lib::SshPubKey("AAAAuser".into()),
            keygrip: horizon_lib::Keygrip("keygrip".into()),
            user_capability_vector: vec![
                horizon_lib::UserCapability::AgentStack,
                horizon_lib::UserCapability::StableCodex,
                horizon_lib::UserCapability::UsageBeat,
            ],
        }],
        editor_option: Some(horizon_lib::Editor::Emacs),
        text_size_option: Some(horizon_lib::TextSize::Large),
        synchronization_vector: vec![],
        microphone_volume_setters: horizon_lib::MicrophoneVolumeSetters(vec![
            horizon_lib::ProgramName("fixture-mixer".into()),
        ]),
        local_mounts: horizon_lib::LocalMounts(vec![
            horizon_lib::LocalMount {
                source: horizon_lib::Source(horizon_lib::HomePath("fixture-source".into())),
                destination: horizon_lib::Destination(horizon_lib::HomePath("fixture-dest".into())),
                access: horizon_lib::Access::ReadOnly,
            },
            horizon_lib::LocalMount {
                source: horizon_lib::Source(horizon_lib::HomePath("fixture-work".into())),
                destination: horizon_lib::Destination(horizon_lib::HomePath(
                    "fixture-target".into(),
                )),
                access: horizon_lib::Access::ReadWrite,
            },
        ]),
    }]);
    assert_deployment_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn a_git_server_capability_crosses_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .push(horizon_lib::NodeCapability::GitServer(
            horizon_lib::NoSettings {},
        ));
    assert_deployment_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn headroom_in_an_actualized_deployment_crosses_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .push(horizon_lib::NodeCapability::Headroom(
            horizon_lib::Headroom {
                low_watermark: horizon_lib::LowWatermark(horizon_lib::Gibibytes(8)),
                high_watermark: horizon_lib::HighWatermark(horizon_lib::Gibibytes(21)),
            },
        ));
    assert_deployment_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
fn assert_deployment_crosses_archive_and_datom(
    definition: impl Into<horizon_lib::AuthoredHorizonDefinition>,
) {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let query = Input::Deploy(meta_signal_lojix::ActualizedDeployment {
        host_deployment: meta_signal_lojix::HostDeployment {
            cluster_name: signal_lojix::ClusterName("production.eu".into()),
            node_name: signal_lojix::NodeName("opencode-test".into()),
            host_composition: signal_lojix::HostComposition::BaseHost,
            proposal_source: signal_lojix::ProposalSource("proposal.datom".into()),
            secrets_input: signal_lojix::SecretsInput::NoSecrets,
            flake_reference: signal_lojix::FlakeReference("github:example/system".into()),
            deployment_transport: signal_lojix::DeploymentTransport {
                nix_store_uri: signal_lojix::NixStoreUri("ssh-ng://builder.invalid".into()),
                ssh_destination: signal_lojix::SshDestination("root@node.invalid".into()),
            },
            deployment_input_mode: signal_lojix::DeploymentInputMode::Horizon,
            deployment_output_selector: signal_lojix::DeploymentOutputSelector {
                flake_attribute: signal_lojix::FlakeAttribute(
                    "checks.x86_64-linux.contract".into(),
                ),
            },
            host_deploy_action: signal_lojix::HostDeployAction::Realize,
            source_revision_policy: signal_lojix::SourceRevisionPolicy::RequireImmutable,
            nix_builder_spec_option: None,
            extra_substituter_vector: vec![],
        },
        authored_horizon_definition_option: Some(definition.into()),
    });
    let sent = query.signalize().expect("signalize Gold definition");
    let received = Signal::<Input>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore Gold definition"), query);
    let rendered = query.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Input>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore Gold definition from Datom");
    assert_eq!(restored, query);
}

#[test]
fn meta_configure_and_reversal_cross_fresh_peer_bytes() {
    for query in [
        Input::Configure(configuration()),
        Input::ReverseConfiguration,
    ] {
        let sent = query.signalize().expect("signalize lifecycle query");
        let received = Signal::<Input>::from(sent.bytes().to_vec());
        assert_eq!(received.restore().expect("restore lifecycle query"), query);
    }

    let response = Output::ConfigurationReversed(signal_lojix::ConfigurationReceipt {
        lojix_nexus_configuration: configuration(),
        meta_configure_occurred: signal_lojix::MetaConfigureOccurred(false),
    });
    let sent = response.signalize().expect("signalize reversal receipt");
    let received = Signal::<Output>::from(sent.bytes().to_vec());
    assert_eq!(
        received.restore().expect("restore reversal receipt"),
        response
    );
}

#[cfg(feature = "datom")]
#[test]
fn datom_round_trip_preserves_named_privileged_query() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let query = pin_query();
    let rendered = query.clone().datomize(vec![]).protosize().textualize();
    assert!(rendered.contains("production.eu"));
    assert!(rendered.contains(".state/cache"));
    let mut pending = Potential::<Input>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore datom query");
    assert_eq!(restored, query);

    let deployment = deployment_with_secret_reference();
    let rendered = deployment.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Input>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore secret-reference deployment");
    assert_eq!(restored, deployment);

    let retirement = user_environment_retirement_query();
    let rendered = retirement.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Input>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore user-environment retirement");
    assert_eq!(restored, retirement);
}

#[cfg(feature = "datom")]
#[test]
fn client_query_keeps_the_authored_pre_actualization_shape() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let wire = deployment_with_secret_reference();
    let Input::Deploy(actualized) = wire else {
        unreachable!()
    };
    let client = meta_signal_lojix::ClientQuery::Deploy(actualized.host_deployment);
    let rendered = client.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<meta_signal_lojix::ClientQuery>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore client deployment");
    assert_eq!(restored, client);

    for client in [
        meta_signal_lojix::ClientQuery::Configure(configuration()),
        meta_signal_lojix::ClientQuery::ReverseConfiguration,
    ] {
        let rendered = client.clone().datomize(vec![]).protosize().textualize();
        let restored = Potential::<meta_signal_lojix::ClientQuery>::from(rendered)
            .actualize(&mut Budget {
                remaining: 4_096,
                reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
                depth: 0,
                maximum_depth: 256,
            })
            .expect("restore client configuration transition");
        assert_eq!(restored, client);
    }
}

#[test]
fn a_deploy_refusal_that_names_no_deployment_crosses_peer_bytes() {
    use meta_signal_lojix::{DeployRefusalReason, RefusedDeploy};

    for deploy_refusal_reason in [
        DeployRefusalReason::ContinuationBudgetExhausted,
        DeployRefusalReason::NoCorrelatedDeployment,
        DeployRefusalReason::DurableWriteFailed,
    ] {
        let response = Output::DeployRefused(RefusedDeploy::Marked(MarkedDeployRefusal {
            deploy_refusal_reason,
            database_marker: DatabaseMarker {
                commit_sequence: signal_lojix::CommitSequence(7),
                state_digest: signal_lojix::StateDigest(3),
            },
        }));
        let sent = response.signalize().expect("signalize deploy refusal");
        let received = Signal::<Output>::from(sent.bytes().to_vec());
        assert_eq!(
            received.restore().expect("restore deploy refusal"),
            response
        );
    }
}

#[cfg(feature = "datom")]
#[test]
fn a_deploy_refusal_renders_its_reason_in_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_lojix::{DeployRefusalReason, RefusedDeploy};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let response = Output::DeployRefused(RefusedDeploy::Marked(MarkedDeployRefusal {
        deploy_refusal_reason: DeployRefusalReason::NoCorrelatedDeployment,
        database_marker: DatabaseMarker {
            commit_sequence: signal_lojix::CommitSequence(7),
            state_digest: signal_lojix::StateDigest(3),
        },
    }));
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    assert!(
        rendered.contains("DeployRefused") && rendered.contains("NoCorrelatedDeployment"),
        "an uncorrelated refusal names itself: {rendered}"
    );
    let restored = Potential::<Output>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore deploy refusal");
    assert_eq!(restored, response);
}

#[cfg(feature = "datom")]
#[test]
fn horizon_0_25_media_center_and_home_root_cross_owner_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition
        .horizon_configuration
        .media_center_configuration_option = Some(horizon_lib::MediaCenterConfiguration {
        user_name: horizon_lib::UserName("media-center".into()),
        resident_terminal: horizon_lib::ResidentTerminal(1),
        auxiliary_terminal: horizon_lib::AuxiliaryTerminal(8),
        media_directory: horizon_lib::MediaDirectory(horizon_lib::HomePath("Media".into())),
    });
    definition.horizon_configuration.home_root_option = Some(horizon_lib::HomeRoot("/home".into()));
    definition.horizon_configuration.generic_nodes.0[0]
        .capabilities
        .0
        .extend([
            horizon_lib::NodeCapability::MemoryCeiling(horizon_lib::MemoryCeiling {
                user_share: horizon_lib::UserShare(horizon_lib::Percent(60)),
                system_share: horizon_lib::SystemShare(horizon_lib::Percent(20)),
            }),
            horizon_lib::NodeCapability::BatteryCare(horizon_lib::BatteryCare {
                resume: horizon_lib::Resume(horizon_lib::Percent(75)),
                limit: horizon_lib::Limit(horizon_lib::Percent(80)),
                full_every: horizon_lib::FullEvery(horizon_lib::Days(30)),
            }),
            horizon_lib::NodeCapability::MediaCenter(horizon_lib::MediaCenter::Auxiliary),
        ]);
    definition.cluster_definition.users = horizon_lib::Users(vec![horizon_lib::UserDefinition {
        user_name: horizon_lib::UserName("li".into()),
        user_role: horizon_lib::UserRole::Code,
        magnitude: horizon_lib::Magnitude::Max,
        keyboard: horizon_lib::Keyboard::Colemak,
        style: horizon_lib::Style::Emacs,
        github_id_option: Some(horizon_lib::GithubId("li".into())),
        boolean_option: Some(true),
        user_pub_key_vector: vec![horizon_lib::UserPubKey {
            node_name: horizon_lib::NodeName("opencode-test".into()),
            ssh_pub_key: horizon_lib::SshPubKey("AAAAuser".into()),
            keygrip: horizon_lib::Keygrip("keygrip".into()),
            user_capability_vector: vec![
                horizon_lib::UserCapability::AgentStack,
                horizon_lib::UserCapability::NexusDevelopment,
            ],
        }],
        editor_option: Some(horizon_lib::Editor::Emacs),
        text_size_option: Some(horizon_lib::TextSize::Large),
        synchronization_vector: Vec::new(),
        microphone_volume_setters: horizon_lib::MicrophoneVolumeSetters(vec![]),
        local_mounts: horizon_lib::LocalMounts(vec![]),
    }]);
    assert_deployment_crosses_archive_and_datom(definition);
}

fn marker() -> DatabaseMarker {
    DatabaseMarker {
        commit_sequence: signal_lojix::CommitSequence(7),
        state_digest: signal_lojix::StateDigest(13),
    }
}

fn deployment_record() -> signal_lojix::DeploymentRecord {
    use signal_lojix::{
        ActivationEffect, AdmissionMarker, ClusterName, CommitSequence, DeploymentEnvironment,
        DeploymentIdentifier, DeploymentLifecycle, DeploymentRecord, DeploymentRequestIdentity,
        DeploymentTerminal, GenerationArtifact, GenerationIdentifier, NodeName,
        RequestedDeploymentAction, SourceRevisionPolicy, StateDigest, TerminalMarker, UserName,
    };

    DeploymentRecord {
        deployment_identifier: DeploymentIdentifier(311),
        generation_identifier: GenerationIdentifier(411),
        deployment_request_identity: DeploymentRequestIdentity {
            deployment_environment: DeploymentEnvironment::UserEnvironment(UserName("ada".into())),
            cluster_name: ClusterName("fixture-cluster".into()),
            node_name: NodeName("fixture-node".into()),
            generation_artifact: GenerationArtifact::UserEnvironment,
            requested_deployment_action: RequestedDeploymentAction::UserEnvironmentRetirement,
            activation_effect: ActivationEffect::UserEnvironmentRetirement,
            source_revision_policy: SourceRevisionPolicy::NoFlakeSource,
            immutable_revision_option: None,
        },
        admission_marker_option: Some(AdmissionMarker {
            commit_sequence: CommitSequence(7),
            state_digest: StateDigest(13),
        }),
        deployment_lifecycle: DeploymentLifecycle::Completed,
        terminal_marker_option: Some(TerminalMarker {
            commit_sequence: CommitSequence(7),
            state_digest: StateDigest(13),
        }),
        deployment_terminal_option: Some(DeploymentTerminal::Succeeded),
    }
}

fn applied_pin() -> meta_signal_lojix::AppliedPin {
    meta_signal_lojix::AppliedPin {
        generation_identifier: signal_lojix::GenerationIdentifier(11),
        pin_label: signal_lojix::PinLabel("release.candidate".into()),
        first_generation_slot: signal_lojix::GenerationSlot::Recent,
        second_generation_slot: signal_lojix::GenerationSlot::Pinned,
        database_marker: marker(),
    }
}

fn applied_unpin() -> meta_signal_lojix::AppliedUnpin {
    meta_signal_lojix::AppliedUnpin {
        generation_identifier: signal_lojix::GenerationIdentifier(11),
        pin_label: signal_lojix::PinLabel("release.candidate".into()),
        first_generation_slot: signal_lojix::GenerationSlot::Pinned,
        second_generation_slot: signal_lojix::GenerationSlot::Recent,
        database_marker: marker(),
    }
}

fn applied_retire() -> meta_signal_lojix::AppliedRetire {
    meta_signal_lojix::AppliedRetire {
        generation_identifier: signal_lojix::GenerationIdentifier(11),
        generation_slot: signal_lojix::GenerationSlot::Recent,
        database_marker: marker(),
    }
}

fn deploy_handle() -> meta_signal_lojix::DeployHandle {
    meta_signal_lojix::DeployHandle {
        deployment_identifier: signal_lojix::DeploymentIdentifier(311),
        database_marker: marker(),
    }
}

fn accepted_test() -> meta_signal_lojix::AcceptedTest {
    meta_signal_lojix::AcceptedTest {
        test_run_identifier: signal_lojix::TestRunIdentifier(5),
        database_marker: marker(),
    }
}

fn configuration_receipt() -> signal_lojix::ConfigurationReceipt {
    signal_lojix::ConfigurationReceipt {
        lojix_nexus_configuration: configuration(),
        meta_configure_occurred: signal_lojix::MetaConfigureOccurred(false),
    }
}

fn generation() -> signal_lojix::Generation {
    signal_lojix::Generation {
        generation_identifier: signal_lojix::GenerationIdentifier(9),
        deployment_identifier: signal_lojix::DeploymentIdentifier(311),
        cluster_name: signal_lojix::ClusterName("production.eu".into()),
        node_name: signal_lojix::NodeName("node-a".into()),
        generation_artifact: signal_lojix::GenerationArtifact::CompleteHost,
        activation_effect: signal_lojix::ActivationEffect::LiveActivation,
        generation_slot: signal_lojix::GenerationSlot::Current,
        closure_path_option: Some(signal_lojix::ClosurePath("/nix/store/closure".into())),
        immutable_revision_option: None,
    }
}

fn node_observation() -> meta_signal_lojix::NodeObservation {
    meta_signal_lojix::NodeObservation {
        running_system: meta_signal_lojix::RunningSystem {
            link_reading: meta_signal_lojix::LinkReading::Closure,
        },
        system_profile: meta_signal_lojix::SystemProfile {
            link_reading: meta_signal_lojix::LinkReading::Other(meta_signal_lojix::ObservedPath(
                "/nix/var/nix/profiles/system".into(),
            )),
        },
        boot_selection: meta_signal_lojix::BootSelection {
            loader_default_entry_option: None,
            firmware_default_entry_option: None,
            firmware_one_shot_entry_option: None,
            selected_system: meta_signal_lojix::SelectedSystem {
                link_reading: meta_signal_lojix::LinkReading::Closure,
            },
        },
        home_observation_vector: vec![meta_signal_lojix::HomeObservation {
            user_name: signal_lojix::UserName("alice".into()),
            home_reading: meta_signal_lojix::HomeReading::NotEmbedded(
                meta_signal_lojix::ObservedPath("/home/alice".into()),
            ),
        }],
    }
}

fn applied_archive() -> meta_signal_lojix::AppliedArchive {
    meta_signal_lojix::AppliedArchive {
        deployment_record: deployment_record(),
        database_marker: marker(),
    }
}

fn applied_reconciliation() -> meta_signal_lojix::AppliedReconciliation {
    meta_signal_lojix::AppliedReconciliation {
        deployment_record: deployment_record(),
        generation: generation(),
        node_observation: node_observation(),
        generation_identifier_vector: vec![signal_lojix::GenerationIdentifier(9)],
        database_marker: marker(),
    }
}

/// Every output, in the authored order, including archive and reconciliation.
fn every_output() -> Vec<(&'static str, Output)> {
    use meta_signal_lojix::{
        ArchiveRejectionReason, DeployRefusalReason, MarkedArchiveRejection,
        MarkedReconciliationRejection, ReconcileRejectionReason, RefusedDeploy, RejectedArchive,
        RejectedDeploy, RejectedReconciliation, RejectedRetire, RejectedTest, RejectedUnpin,
        RetireRejectionReason, TargetTools, TestRejectionReason, UnpinRejectionReason,
    };

    vec![
        ("Configured", Output::Configured(configuration_receipt())),
        (
            "ConfigurationReversed",
            Output::ConfigurationReversed(configuration_receipt()),
        ),
        ("Retired", Output::Retired(applied_retire())),
        ("Pinned", Output::Pinned(applied_pin())),
        ("DeployAccepted", Output::DeployAccepted(deploy_handle())),
        ("Tested", Output::Tested(accepted_test())),
        ("Unpinned", Output::Unpinned(applied_unpin())),
        (
            "TargetToolSet",
            Output::TargetToolSet(TargetTools {
                systemd_run_path_option: None,
                bash_path_option: None,
                systemctl_path_option: None,
                runuser_path_option: None,
                nix_env_path_option: None,
            }),
        ),
        (
            "TargetToolsRead",
            Output::TargetToolsRead(TargetTools {
                systemd_run_path_option: None,
                bash_path_option: None,
                systemctl_path_option: None,
                runuser_path_option: None,
                nix_env_path_option: None,
            }),
        ),
        ("Archived", Output::Archived(applied_archive())),
        ("Reconciled", Output::Reconciled(applied_reconciliation())),
        (
            "ConfigurationRejected",
            Output::ConfigurationRejected(signal_lojix::ConfigurationRejection {
                configuration_rejection_reason:
                    signal_lojix::ConfigurationRejectionReason::InvalidConfiguration,
            }),
        ),
        (
            "PinRejected",
            Output::PinRejected(RejectedPin::Marked(MarkedPinRejection {
                pin_rejection_reason: PinRejectionReason::PinLabelInUse,
                database_marker: marker(),
            })),
        ),
        (
            "DeployRejected",
            Output::DeployRejected(RejectedDeploy {
                deployment_record: deployment_record(),
            }),
        ),
        (
            "DeployRefused",
            Output::DeployRefused(RefusedDeploy::Marked(MarkedDeployRefusal {
                deploy_refusal_reason: DeployRefusalReason::NoCorrelatedDeployment,
                database_marker: marker(),
            })),
        ),
        (
            "TestRejected",
            Output::TestRejected(RejectedTest::Marked(MarkedTestRejection {
                test_rejection_reason: TestRejectionReason::NodeUnknown,
                database_marker: marker(),
            })),
        ),
        (
            "UnpinRejected",
            Output::UnpinRejected(RejectedUnpin::Marked(MarkedUnpinRejection {
                unpin_rejection_reason: UnpinRejectionReason::PinLabelUnknown,
                database_marker: marker(),
            })),
        ),
        (
            "DeployTerminal",
            Output::DeployTerminal(deployment_record()),
        ),
        (
            "RetireRejected",
            Output::RetireRejected(RejectedRetire::Marked(MarkedRetireRejection {
                retire_rejection_reason: RetireRejectionReason::GenerationUnknown,
                database_marker: marker(),
            })),
        ),
        (
            "TargetToolsRejected",
            Output::TargetToolsRejected(
                meta_signal_lojix::TargetToolsRejectionReason::StoreUnreadable,
            ),
        ),
        (
            "ArchiveRejected",
            Output::ArchiveRejected(RejectedArchive::Marked(MarkedArchiveRejection {
                archive_rejection_reason: ArchiveRejectionReason::NodeUnreachable,
                database_marker: marker(),
            })),
        ),
        (
            "ReconcileRejected",
            Output::ReconcileRejected(RejectedReconciliation::Marked(
                MarkedReconciliationRejection {
                    reconcile_rejection_reason: ReconcileRejectionReason::NodeUnknown,
                    node_observation_option: Some(node_observation()),
                    database_marker: marker(),
                },
            )),
        ),
    ]
}

#[test]
fn every_output_crosses_fresh_peer_bytes() {
    for (head, output) in every_output() {
        let sent = output.signalize().expect("signalize output");
        let received = Signal::<Output>::from(sent.bytes().to_vec());
        assert_eq!(
            received.restore().expect("restore output"),
            output,
            "{head}"
        );
    }
}

#[test]
fn archive_unreachable_requires_the_renewed_owner_greeting() {
    use signal::{Contracted, Handshake, HandshakeReceipt};

    let source = meta_signal_lojix::ETHOS;
    let previous = source.replacen(
        " DeploymentPipelineRunning NodeUnreachable ]",
        " DeploymentPipelineRunning ]",
        1,
    );
    assert_ne!(previous, source);
    assert_eq!(
        Input::receipt(&Handshake::of_source(&previous)),
        HandshakeReceipt::ContractMismatch(Input::contract_digest())
    );
    assert_eq!(
        Input::receipt(&Input::greeting()),
        HandshakeReceipt::Greeted(Input::contract_digest())
    );
}

#[cfg(feature = "datom")]
#[test]
fn archive_unreachable_names_the_held_node_refusal_and_its_marker() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use meta_signal_lojix::{ArchiveRejectionReason, MarkedArchiveRejection, RejectedArchive};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let output = Output::ArchiveRejected(RejectedArchive::Marked(MarkedArchiveRejection {
        archive_rejection_reason: ArchiveRejectionReason::NodeUnreachable,
        database_marker: marker(),
    }));
    let restored = Potential::<Output>::from("ArchiveRejected.Marked.{ NodeUnreachable { 7 13 } }")
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
            depth: 0,
            maximum_depth: 256,
        })
        .expect("read the typed archive refusal");
    assert_eq!(restored, output);
    let rendered = restored.datomize(vec![]).protosize().textualize();
    assert!(
        rendered.starts_with("ArchiveRejected.Marked."),
        "{rendered}"
    );
    assert!(rendered.contains("NodeUnreachable"), "{rendered}");
}

#[cfg(feature = "datom")]
#[test]
fn every_output_reads_and_prints_by_its_head() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    for (head, output) in every_output() {
        let rendered = output.clone().datomize(vec![]).protosize().textualize();
        assert!(
            rendered.starts_with(&format!("{head}.")),
            "{head} prints under its own head: {rendered}"
        );
        let restored = Potential::<Output>::from(rendered.clone())
            .actualize(&mut Budget {
                remaining: 4_096,
                reader: ReaderBudget::try_from(4_096).expect("bounded reader budget"),
                depth: 0,
                maximum_depth: 256,
            })
            .expect("read the printed output");
        assert_eq!(restored, output, "{head}");
        assert_eq!(
            restored.datomize(vec![]).protosize().textualize(),
            rendered,
            "{head} prints as it was read"
        );
    }
}

/// A nexus that accepts every input, so that the output of each answer is the
/// one the generated `Answering` pairs with that input.
struct AcceptingNexus;

impl meta_signal_lojix::Answering for AcceptingNexus {
    fn configure(
        &self,
        _lojix_nexus_configuration: &signal_lojix::LojixNexusConfiguration,
    ) -> Result<signal_lojix::ConfigurationReceipt, Output> {
        Ok(configuration_receipt())
    }

    fn reverse_configuration(&self) -> Result<signal_lojix::ConfigurationReceipt, Output> {
        Ok(configuration_receipt())
    }

    fn retire(
        &self,
        _retirement_request: &meta_signal_lojix::RetirementRequest,
    ) -> Result<meta_signal_lojix::AppliedRetire, Output> {
        Ok(applied_retire())
    }

    fn pin(&self, _pin_request: &PinRequest) -> Result<meta_signal_lojix::AppliedPin, Output> {
        Ok(applied_pin())
    }

    fn deploy(
        &self,
        _actualized_deploy_submission: &meta_signal_lojix::ActualizedDeployment,
    ) -> Result<meta_signal_lojix::DeployHandle, Output> {
        Ok(deploy_handle())
    }

    fn test(
        &self,
        _test_request: &meta_signal_lojix::TestRequest,
    ) -> Result<meta_signal_lojix::AcceptedTest, Output> {
        Ok(accepted_test())
    }

    fn unpin(
        &self,
        _unpin_request: &meta_signal_lojix::UnpinRequest,
    ) -> Result<meta_signal_lojix::AppliedUnpin, Output> {
        Ok(applied_unpin())
    }

    fn set_target_tool(
        &self,
        _target_tool_setting: &meta_signal_lojix::TargetToolSetting,
    ) -> Result<meta_signal_lojix::TargetTools, Output> {
        Ok(meta_signal_lojix::TargetTools {
            systemd_run_path_option: None,
            bash_path_option: None,
            systemctl_path_option: None,
            runuser_path_option: None,
            nix_env_path_option: None,
        })
    }

    fn read_target_tools(&self) -> Result<meta_signal_lojix::TargetTools, Output> {
        Ok(meta_signal_lojix::TargetTools {
            systemd_run_path_option: None,
            bash_path_option: None,
            systemctl_path_option: None,
            runuser_path_option: None,
            nix_env_path_option: None,
        })
    }

    fn archive(
        &self,
        _archive_request: &meta_signal_lojix::ArchiveRequest,
    ) -> Result<meta_signal_lojix::AppliedArchive, Output> {
        Ok(applied_archive())
    }

    fn reconcile(
        &self,
        _reconcile_request: &meta_signal_lojix::ReconcileRequest,
    ) -> Result<meta_signal_lojix::AppliedReconciliation, Output> {
        Ok(applied_reconciliation())
    }
}

#[test]
fn the_nth_output_answers_the_nth_input() {
    use meta_signal_lojix::Answerable;

    let inputs = [
        Input::Configure(configuration()),
        Input::ReverseConfiguration,
        Input::Retire(meta_signal_lojix::RetirementRequest::Generation(
            meta_signal_lojix::GenerationRetirement {
                cluster_name: signal_lojix::ClusterName("fixture-cluster".into()),
                node_name: signal_lojix::NodeName("fixture-node".into()),
                generation_identifier: signal_lojix::GenerationIdentifier(11),
            },
        )),
        pin_query(),
        deployment_with_secret_reference(),
        Input::Test(meta_signal_lojix::TestRequest::Check(
            meta_signal_lojix::QuickCheck(vec![signal_lojix::NodeName("fixture-node".into())]),
        )),
        Input::Unpin(meta_signal_lojix::UnpinRequest {
            cluster_name: signal_lojix::ClusterName("fixture-cluster".into()),
            node_name: signal_lojix::NodeName("fixture-node".into()),
            pin_label: signal_lojix::PinLabel("release.candidate".into()),
        }),
        Input::SetTargetTool(meta_signal_lojix::TargetToolSetting::SystemdRun(
            meta_signal_lojix::SystemdRunPath("/bin/systemd-run".into()),
        )),
        Input::ReadTargetTools,
        Input::Archive(meta_signal_lojix::ArchiveRequest {
            cluster_name: signal_lojix::ClusterName("fixture-cluster".into()),
            node_name: signal_lojix::NodeName("fixture-node".into()),
            deployment_identifier: signal_lojix::DeploymentIdentifier(311),
        }),
        Input::Reconcile(meta_signal_lojix::ReconcileRequest {
            cluster_name: signal_lojix::ClusterName("fixture-cluster".into()),
            node_name: signal_lojix::NodeName("fixture-node".into()),
            deployment_identifier: signal_lojix::DeploymentIdentifier(311),
            closure_path: signal_lojix::ClosurePath("/nix/store/closure".into()),
            deployment_transport: signal_lojix::DeploymentTransport {
                nix_store_uri: signal_lojix::NixStoreUri("ssh-ng://builder.invalid".into()),
                ssh_destination: signal_lojix::SshDestination("root@node.invalid".into()),
            },
            node_observation_source: meta_signal_lojix::NodeObservationSource {
                running_system_link: meta_signal_lojix::RunningSystemLink(
                    "/run/current-system".into(),
                ),
                system_profile_link: meta_signal_lojix::SystemProfileLink(
                    "/nix/var/nix/profiles/system".into(),
                ),
                boot_loader_directory: meta_signal_lojix::BootLoaderDirectory(
                    "/boot/loader/entries".into(),
                ),
                firmware_variable_directory: meta_signal_lojix::FirmwareVariableDirectory(
                    "/sys/firmware/efi/efivars".into(),
                ),
                home_link_vector: vec![],
            },
        }),
    ];
    let answers: Vec<Output> = every_output()
        .into_iter()
        .map(|(_, output)| output)
        .take(inputs.len())
        .collect();
    for (position, (input, expected)) in inputs.iter().zip(answers).enumerate() {
        assert_eq!(
            input.answer(&AcceptingNexus),
            expected,
            "the input at position {position} is answered by the output at that position"
        );
    }
}

fn unreadable_commit_sequence_refusals() -> [(Output, &'static str); 7] {
    use meta_signal_lojix::{
        RefusedDeploy, RejectedArchive, RejectedReconciliation, RejectedRetire, RejectedTest,
        RejectedUnpin,
    };
    [
        (
            Output::PinRejected(RejectedPin::CommitSequenceUnreadable),
            "PinRejected.CommitSequenceUnreadable",
        ),
        (
            Output::UnpinRejected(RejectedUnpin::CommitSequenceUnreadable),
            "UnpinRejected.CommitSequenceUnreadable",
        ),
        (
            Output::RetireRejected(RejectedRetire::CommitSequenceUnreadable),
            "RetireRejected.CommitSequenceUnreadable",
        ),
        (
            Output::TestRejected(RejectedTest::CommitSequenceUnreadable),
            "TestRejected.CommitSequenceUnreadable",
        ),
        (
            Output::DeployRefused(RefusedDeploy::CommitSequenceUnreadable),
            "DeployRefused.CommitSequenceUnreadable",
        ),
        (
            Output::ArchiveRejected(RejectedArchive::CommitSequenceUnreadable),
            "ArchiveRejected.CommitSequenceUnreadable",
        ),
        (
            Output::ReconcileRejected(RejectedReconciliation::CommitSequenceUnreadable),
            "ReconcileRejected.CommitSequenceUnreadable",
        ),
    ]
}

#[test]
fn each_refusal_without_a_readable_commit_sequence_crosses_peer_bytes() {
    for (output, _) in unreadable_commit_sequence_refusals() {
        let sent = output
            .signalize()
            .expect("signalize unreadable commit sequence");
        let received = Signal::<Output>::from(sent.bytes().to_vec());
        assert_eq!(
            received
                .restore()
                .expect("restore unreadable commit sequence"),
            output
        );
    }
}

#[cfg(feature = "datom")]
#[test]
fn each_refusal_without_a_readable_commit_sequence_carries_no_marker_in_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};
    for (output, expected) in unreadable_commit_sequence_refusals() {
        let rendered = output.clone().datomize(vec![]).protosize().textualize();
        assert_eq!(rendered.trim(), expected);
        let restored = Potential::<Output>::from(rendered)
            .actualize(&mut Budget {
                remaining: 4_096,
                reader: ReaderBudget::try_from(4_096_usize).unwrap(),
                depth: 0,
                maximum_depth: 256,
            })
            .expect("restore unreadable commit sequence");
        assert_eq!(restored, output);
    }
}

#[cfg(feature = "datom")]
#[test]
fn the_owner_client_reads_the_three_additional_target_tools() {
    use datom_codec::{Actualizing, Budget, Potential};
    use meta_signal_lojix::{
        ClientQuery, NixEnvPath, RunuserPath, SystemctlPath, TargetToolSetting,
    };
    use protos::ReaderBudget;

    let read = |text: &str| {
        Potential::<ClientQuery>::from(text.to_owned())
            .actualize(&mut Budget {
                remaining: 4_096,
                reader: ReaderBudget::try_from(4_096).unwrap(),
                depth: 0,
                maximum_depth: 256,
            })
            .unwrap()
    };
    for (text, setting) in [
        (
            "SetTargetTool.Systemctl./owner/bin/systemctl",
            TargetToolSetting::Systemctl(SystemctlPath("/owner/bin/systemctl".into())),
        ),
        (
            "SetTargetTool.Runuser./owner/bin/runuser",
            TargetToolSetting::Runuser(RunuserPath("/owner/bin/runuser".into())),
        ),
        (
            "SetTargetTool.NixEnv./owner/bin/nix-env",
            TargetToolSetting::NixEnv(NixEnvPath("/owner/bin/nix-env".into())),
        ),
    ] {
        assert_eq!(read(text), ClientQuery::SetTargetTool(setting));
    }
}

#[cfg(feature = "datom")]
#[test]
fn a_hardware_catalogue_crosses_the_owner_signal_as_authored_data() {
    use horizon_lib::{AuthoredHorizonDefinition, DatomDecoding};

    let definition = AuthoredHorizonDefinition::decode(
        "{ { [] { fixture.invalid [] } None None Some.{
               [ { PartName.fixture-gpu [ DecodesH264 ] [] } ]
               [ { fixture-model [ fixture-gpu ] } ] } }
           { production.eu [] [] [] [] { Max [] [] [] } None } }",
    )
    .expect("hardware-bearing proposal");
    assert_deployment_crosses_archive_and_datom(definition);
}

#[test]
fn previous_owner_is_refused_before_reading_the_changed_proposal_archive() {
    use signal::{Contracted, HandshakeReceipt};

    struct PreviousOwner;
    impl Contracted for PreviousOwner {
        const CONTRACT_SOURCE: &'static str = include_str!("fixtures/owner-0.15.14.ethos");
    }

    struct ServingOwner;
    impl Contracted for ServingOwner {
        const CONTRACT_SOURCE: &'static str = include_str!("fixtures/owner-0.15.15.ethos");
    }
    struct LayoutOwner;
    impl Contracted for LayoutOwner {
        const CONTRACT_SOURCE: &'static str = include_str!("fixtures/owner-0.15.8.ethos");
    }
    for greeting in [ServingOwner::greeting(), LayoutOwner::greeting()] {
        assert_eq!(
            Input::receipt(&greeting),
            HandshakeReceipt::ContractMismatch(Input::contract_digest())
        );
    }
    assert_eq!(
        Input::receipt(&PreviousOwner::greeting()),
        HandshakeReceipt::ContractMismatch(Input::contract_digest())
    );
}
