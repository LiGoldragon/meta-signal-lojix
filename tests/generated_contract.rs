use meta_signal_lojix::{PinRejectionReason, PinRequest, Query, RejectedPin, Response};
use signal::{ByteViewable, Restorable, Signal, Signalizable};
use signal_lojix::DatabaseMarker;

fn configuration() -> signal_lojix::LojixNexusConfiguration {
    signal_lojix::LojixNexusConfiguration {
        ordinary_socket_path: "/run/lojix/ordinary.sock".into(),
        ordinary_socket_mode: 0o660,
        owner_socket_path: "/run/lojix/meta.sock".into(),
        owner_socket_mode: 0o600,
        state_directory_path: "/var/lib/lojix".into(),
        daemon_host: "deployment.host".into(),
        test_defaults_choice: signal_lojix::TestDefaultsChoice::NoTestDefaults,
    }
}

fn pin_query() -> Query {
    Query::Pin(PinRequest {
        cluster_name: "production.eu".into(),
        node_name: ".state/cache".into(),
        generation_identifier: 11,
        pin_label: "release.candidate".into(),
    })
}

fn user_environment_retirement_query() -> Query {
    Query::Retire(meta_signal_lojix::RetirementRequest::UserEnvironment(
        meta_signal_lojix::UserEnvironmentRetirement {
            cluster_name: "fixture-cluster".into(),
            node_name: "fixture-node".into(),
            user_name: "ada".into(),
            deployment_transport: signal_lojix::DeploymentTransport {
                nix_store_uri: "ssh-ng://copy.invalid".into(),
                ssh_destination: "root@target.invalid".into(),
            },
        },
    ))
}

fn deployment_with_secret_reference() -> Query {
    Query::Deploy(meta_signal_lojix::ActualizedDeploySubmission {
        deploy_submission: meta_signal_lojix::DeploySubmission::Host(
            meta_signal_lojix::HostDeployment {
                cluster_name: "production.eu".into(),
                node_name: "node-a".into(),
                host_composition: signal_lojix::HostComposition::BaseHost,
                proposal_source: "proposal.datom".into(),
                secrets_input: signal_lojix::SecretsInput::SecretsDirectory(
                    "fixture-secret-directory".into(),
                ),
                flake_reference: "github:example/system".into(),
                deployment_transport: signal_lojix::DeploymentTransport {
                    nix_store_uri: "ssh-ng://builder.invalid".into(),
                    ssh_destination: "root@node.invalid".into(),
                },
                deployment_input_mode: signal_lojix::DeploymentInputMode::Horizon,
                deployment_output_selector: signal_lojix::DeploymentOutputSelector {
                    flake_attribute: "nixosConfigurations.node.config.system.build.toplevel".into(),
                },
                activation_backend: signal_lojix::ActivationBackend::NixosSystemdBootV1,
                host_deploy_action: signal_lojix::HostDeployAction::Realize,
                source_revision_policy: signal_lojix::SourceRevisionPolicy::ResolveAndRecord,
                nix_builder_spec_option: None,
                extra_substituter_vector: vec![],
            },
        ),
        horizon_definition_option: Some(minimal_horizon_definition()),
    })
}

fn minimal_horizon_definition() -> horizon_lib::HorizonDefinition {
    horizon_lib::HorizonDefinition {
        horizon_configuration: horizon_lib::HorizonConfiguration {
            generic_nodes: vec![horizon_lib::NodeDefinition {
                node_name: "opencode-test".into(),
                node_variant: horizon_lib::NodeVariant::Live(horizon_lib::LiveDefinition {}),
                first_magnitude: horizon_lib::Magnitude::Min,
                second_magnitude: horizon_lib::Magnitude::Min,
                machine_definition: horizon_lib::MachineDefinition::Metal(
                    horizon_lib::Metal_Data {
                        architecture: horizon_lib::Architecture::X86_64,
                        hardware: horizon_lib::Hardware {
                            integer: 1,
                            model_name_option: None,
                            mother_board_option: None,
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
                        first_interface: "enp1s0".into(),
                        second_interface: "wlp2s0".into(),
                        wlan_band: horizon_lib::WlanBand::FiveG,
                        integer: 36,
                        wlan_standard: horizon_lib::WlanStandard::Wifi6,
                        secret_reference_option: Some(horizon_lib::SecretReference {
                            secret_name: "router-wifi-password".into(),
                        }),
                        backup_wireless_option: None,
                        country_code: "MX".into(),
                    }),
                },
                node_keys: horizon_lib::NodeKeys {
                    ssh_pub_key: "ssh-ed25519 AAAAfixture".into(),
                    nix_pub_key_option: None,
                    yggdrasil_key_option: None,
                },
                boolean_option: None,
                capabilities: vec![
                    horizon_lib::NodeCapability::OpenCodeTesting("li".into()),
                    horizon_lib::NodeCapability::Router(horizon_lib::NoSettings {}),
                    horizon_lib::NodeCapability::TailnetController(
                        horizon_lib::TailnetController_Data {
                            certificate_authority_option: Some(
                                "-----BEGIN CERTIFICATE-----fixture".into(),
                            ),
                            tls_certificate_reference: horizon_lib::TlsCertificateReference {
                                secret_name: "headscale-tls-certificate".into(),
                            },
                            tls_key_reference: horizon_lib::TlsKeyReference {
                                secret_name: "headscale-tls-key".into(),
                            },
                        },
                    ),
                    horizon_lib::NodeCapability::TailnetClient(horizon_lib::SecretReference {
                        secret_name: "tailnet-preauth-key".into(),
                    }),
                    horizon_lib::NodeCapability::UsbDownlink(horizon_lib::UsbDownlink_Data {
                        ipv4_cidr: "10.47.0.1/24".into(),
                    }),
                ],
                fixed_location_option: None,
            }],
            domain_configuration: horizon_lib::DomainConfiguration {
                string: "internal.invalid".into(),
                domain_name_vector: vec![],
            },
        },
        cluster_definition: horizon_lib::ClusterDefinition {
            cluster_name: "production.eu".into(),
            cluster_nodes: vec![],
            generic_node_names: vec![],
            users: vec![],
            domains: vec![],
            cluster_trust: horizon_lib::ClusterTrust {
                magnitude: horizon_lib::Magnitude::Zero,
                cluster_trust_entry_vector: vec![],
                node_trust_entry_vector: vec![],
                user_trust_entry_vector: vec![],
            },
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
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore query"), query);

    let response = Response::PinRejected(RejectedPin {
        pin_rejection_reason: PinRejectionReason::PinLabelInUse,
        database_marker: DatabaseMarker {
            commit_sequence: 7,
            state_digest: 13,
        },
    });
    let sent = response.signalize().expect("signalize response");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore response"), response);
}

#[test]
fn user_environment_retirement_request_crosses_fresh_peer_bytes() {
    let query = user_environment_retirement_query();
    let sent = query
        .signalize()
        .expect("signalize user-environment retirement");
    let received = Signal::<Query>::from(sent.bytes().to_vec());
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
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore deployment query"), query);
}

#[test]
fn archived_host_query_is_byte_identical_to_0_14_9() {
    let legacy = include_bytes!("fixtures/deploy-host.bin");
    let current = deployment_with_secret_reference();
    let sent = current.signalize().expect("archive Host request");
    assert_eq!(sent.bytes(), legacy);
    let received = Signal::<Query>::from(legacy.to_vec());
    assert_eq!(received.restore().expect("restore old Host query"), current);
}

#[test]
fn archived_retired_deploy_tags_remain_distinct_from_active_host() {
    use meta_signal_lojix::{ActualizedDeploySubmission, DeploySubmission, HostDeployment};
    use signal_lojix::ActivationBackend;

    let retired_environment = include_bytes!("fixtures/deploy-user-environment.bin");
    let retired_backend = include_bytes!("fixtures/deploy-host-retired-backend.bin");
    let environment_request = Signal::<Query>::from(retired_environment.to_vec())
        .restore()
        .expect("restore old deployment tag as an opaque reservation");
    let backend_request = Signal::<Query>::from(retired_backend.to_vec())
        .restore()
        .expect("restore old backend tag as an explicit reservation");
    assert!(matches!(
        environment_request,
        Query::Deploy(ActualizedDeploySubmission {
            deploy_submission: DeploySubmission::ReservedDeploy(_),
            horizon_definition_option: Some(_),
        })
    ));
    assert!(matches!(
        backend_request,
        Query::Deploy(ActualizedDeploySubmission {
            deploy_submission: DeploySubmission::Host(HostDeployment {
                activation_backend: ActivationBackend::ReservedActivationBackend,
                ..
            }),
            horizon_definition_option: Some(_),
        })
    ));
}

#[cfg(feature = "datom")]
#[test]
fn old_host_datom_still_composes_but_retired_deploy_text_does_not() {
    use datom_codec::{Actualizing, Budget, Potential};
    use meta_signal_lojix::{ClientQuery, DeploySubmission};
    use protos::ReaderBudget;

    let compose = |text: &str| {
        Potential::<ClientQuery>::from(text.to_owned()).actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
    };
    let host = "Deploy.Host.{ production.eu node-a BaseHost proposal.datom NoSecrets github:example/system { ssh-ng://builder.invalid root@node.invalid } Direct { checks.fixture } NixosSystemdBootV1 Realize ResolveAndRecord None [] }";
    let stale = "Deploy.UserEnvironment.{ production.eu node-a fixture-user proposal.datom NoSecrets github:example/system { ssh-ng://builder.invalid root@node.invalid } Direct { checks.fixture } HomeManagerNixProfileV1 ActivateNow ResolveAndRecord None [] }";
    assert!(matches!(
        compose(host),
        Ok(ClientQuery::Deploy(DeploySubmission::Host(_)))
    ));
    assert!(compose(stale).is_err());
    assert!(compose(&host.replace("NixosSystemdBootV1", "HomeManagerNixProfileV1")).is_err());
    assert!(compose("Deploy.ReservedDeploy.{}").is_err());
}

#[cfg(feature = "datom")]
#[test]
fn peer_bytes_restore_gold_opencode_testing_decimal_location() {
    assert_deployment_crosses_archive_and_datom(gold_horizon_definition_with_decimal_location());
}

#[cfg(feature = "datom")]
#[test]
fn a_user_key_carrying_agent_stack_and_stable_codex_crosses_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition.cluster_definition.users = vec![horizon_lib::UserDefinition {
        user_name: "li".into(),
        user_role: horizon_lib::UserRole::Code,
        magnitude: horizon_lib::Magnitude::Max,
        keyboard: horizon_lib::Keyboard::Colemak,
        style: horizon_lib::Style::Emacs,
        github_id_option: Some("li".into()),
        boolean_option: Some(true),
        user_pub_key_vector: vec![horizon_lib::UserPubKey {
            node_name: "opencode-test".into(),
            ssh_pub_key: "AAAAuser".into(),
            keygrip: "keygrip".into(),
            user_capability_vector: vec![
                horizon_lib::UserCapability::AgentStack,
                horizon_lib::UserCapability::StableCodex,
            ],
        }],
        editor_option: Some(horizon_lib::Editor::Emacs),
        text_size_option: Some(horizon_lib::TextSize::Large),
        synchronization_vector: vec![],
    }];
    assert_deployment_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn a_git_server_capability_crosses_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition.horizon_configuration.generic_nodes[0]
        .capabilities
        .push(horizon_lib::NodeCapability::GitServer(
            horizon_lib::NoSettings {},
        ));
    assert_deployment_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
#[test]
fn headroom_in_an_actualized_deployment_crosses_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition.horizon_configuration.generic_nodes[0]
        .capabilities
        .push(horizon_lib::NodeCapability::Headroom(
            horizon_lib::Headroom {
                low_watermark: 8,
                high_watermark: 21,
            },
        ));
    assert_deployment_crosses_archive_and_datom(definition);
}

#[cfg(feature = "datom")]
fn assert_deployment_crosses_archive_and_datom(definition: horizon_lib::HorizonDefinition) {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let query = Query::Deploy(meta_signal_lojix::ActualizedDeploySubmission {
        deploy_submission: meta_signal_lojix::DeploySubmission::Host(
            meta_signal_lojix::HostDeployment {
                cluster_name: "production.eu".into(),
                node_name: "opencode-test".into(),
                host_composition: signal_lojix::HostComposition::BaseHost,
                proposal_source: "proposal.datom".into(),
                secrets_input: signal_lojix::SecretsInput::NoSecrets,
                flake_reference: "github:example/system".into(),
                deployment_transport: signal_lojix::DeploymentTransport {
                    nix_store_uri: "ssh-ng://builder.invalid".into(),
                    ssh_destination: "root@node.invalid".into(),
                },
                deployment_input_mode: signal_lojix::DeploymentInputMode::Horizon,
                deployment_output_selector: signal_lojix::DeploymentOutputSelector {
                    flake_attribute: "checks.x86_64-linux.contract".into(),
                },
                activation_backend: signal_lojix::ActivationBackend::NixosSystemdBootV1,
                host_deploy_action: signal_lojix::HostDeployAction::Realize,
                source_revision_policy: signal_lojix::SourceRevisionPolicy::RequireImmutable,
                nix_builder_spec_option: None,
                extra_substituter_vector: vec![],
            },
        ),
        horizon_definition_option: Some(definition),
    });
    let sent = query.signalize().expect("signalize Gold definition");
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore Gold definition"), query);
    let rendered = query.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Query>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore Gold definition from Datom");
    assert_eq!(restored, query);
}

#[test]
fn meta_configure_and_reversal_cross_fresh_peer_bytes() {
    for query in [
        Query::Configure(configuration()),
        Query::ReverseConfiguration,
    ] {
        let sent = query.signalize().expect("signalize lifecycle query");
        let received = Signal::<Query>::from(sent.bytes().to_vec());
        assert_eq!(received.restore().expect("restore lifecycle query"), query);
    }

    let response = Response::ConfigurationReversed(signal_lojix::ConfigurationReceipt {
        lojix_nexus_configuration: configuration(),
        meta_configure_occurred: false,
    });
    let sent = response.signalize().expect("signalize reversal receipt");
    let received = Signal::<Response>::from(sent.bytes().to_vec());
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
    let mut pending = Potential::<Query>::from(rendered);
    let restored = pending
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore datom query");
    assert_eq!(restored, query);

    let deployment = deployment_with_secret_reference();
    let rendered = deployment.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Query>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore secret-reference deployment");
    assert_eq!(restored, deployment);

    let retirement = user_environment_retirement_query();
    let rendered = retirement.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Query>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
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
    let Query::Deploy(actualized) = wire else {
        unreachable!()
    };
    let client = meta_signal_lojix::ClientQuery::Deploy(actualized.deploy_submission);
    let rendered = client.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<meta_signal_lojix::ClientQuery>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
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
                reader: ReaderBudget { remaining: 4_096 },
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

    for (archived_reason_tag, deploy_refusal_reason) in [
        (0, DeployRefusalReason::ContinuationBudgetExhausted),
        (1, DeployRefusalReason::NoCorrelatedDeployment),
        (2, DeployRefusalReason::DurableWriteFailed),
        (3, DeployRefusalReason::UnsupportedDeployAction),
    ] {
        assert_eq!(archived_tag(&deploy_refusal_reason), archived_reason_tag);
        let response = Response::DeployRefused(RefusedDeploy {
            deploy_refusal_reason,
            database_marker: DatabaseMarker {
                commit_sequence: 7,
                state_digest: 3,
            },
        });
        let sent = response.signalize().expect("signalize deploy refusal");
        let received = Signal::<Response>::from(sent.bytes().to_vec());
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

    let response = Response::DeployRefused(RefusedDeploy {
        deploy_refusal_reason: DeployRefusalReason::NoCorrelatedDeployment,
        database_marker: DatabaseMarker {
            commit_sequence: 7,
            state_digest: 3,
        },
    });
    let rendered = response.clone().datomize(vec![]).protosize().textualize();
    assert!(
        rendered.contains("DeployRefused") && rendered.contains("NoCorrelatedDeployment"),
        "an uncorrelated refusal names itself: {rendered}"
    );
    let restored = Potential::<Response>::from(rendered)
        .actualize(&mut Budget {
            remaining: 4_096,
            reader: ReaderBudget { remaining: 4_096 },
            depth: 0,
            maximum_depth: 256,
        })
        .expect("restore deploy refusal");
    assert_eq!(restored, response);
}

#[cfg(feature = "datom")]
#[test]
fn horizon_0_23_capabilities_cross_archive_and_datom() {
    let mut definition = minimal_horizon_definition();
    definition.horizon_configuration.generic_nodes[0]
        .capabilities
        .extend([
            horizon_lib::NodeCapability::MemoryCeiling(horizon_lib::MemoryCeiling {
                user_share: 60,
                system_share: 20,
            }),
            horizon_lib::NodeCapability::BatteryCare(horizon_lib::BatteryCare {
                resume: 75,
                limit: 80,
                full_every: 30,
            }),
            horizon_lib::NodeCapability::MediaCenter(horizon_lib::MediaCenter::Resident),
        ]);
    definition.cluster_definition.users = vec![horizon_lib::UserDefinition {
        user_name: "li".into(),
        user_role: horizon_lib::UserRole::Code,
        magnitude: horizon_lib::Magnitude::Max,
        keyboard: horizon_lib::Keyboard::Colemak,
        style: horizon_lib::Style::Emacs,
        github_id_option: Some("li".into()),
        boolean_option: Some(true),
        user_pub_key_vector: vec![horizon_lib::UserPubKey {
            node_name: "opencode-test".into(),
            ssh_pub_key: "AAAAuser".into(),
            keygrip: "keygrip".into(),
            user_capability_vector: vec![
                horizon_lib::UserCapability::AgentStack,
                horizon_lib::UserCapability::NexusDevelopment,
            ],
        }],
        editor_option: Some(horizon_lib::Editor::Emacs),
        text_size_option: Some(horizon_lib::TextSize::Large),
        synchronization_vector: Vec::new(),
    }];
    assert_deployment_crosses_archive_and_datom(definition);
}

fn archive_query() -> Query {
    Query::Archive(meta_signal_lojix::ArchiveRequest {
        cluster_name: "goldragon".into(),
        node_name: "ouranos".into(),
        deployment_identifier: 779,
    })
}

fn archived_record() -> signal_lojix::DeploymentRecord {
    signal_lojix::DeploymentRecord {
        deployment_identifier: 779,
        generation_identifier: 41,
        deployment_request_identity: signal_lojix::DeploymentRequestIdentity {
            deployment_environment: signal_lojix::DeploymentEnvironment::HostEnvironment,
            cluster_name: "goldragon".into(),
            node_name: "ouranos".into(),
            generation_artifact: signal_lojix::GenerationArtifact::CompleteHost,
            requested_deployment_action: signal_lojix::RequestedDeploymentAction::Host(
                signal_lojix::HostDeployAction::ActivateNow,
            ),
            activation_effect: signal_lojix::ActivationEffect::LiveActivation,
            source_revision_policy: signal_lojix::SourceRevisionPolicy::ResolveAndRecord,
            immutable_revision_option: None,
        },
        admission_marker_option: None,
        deployment_lifecycle: signal_lojix::DeploymentLifecycle::Copying,
        terminal_marker_option: None,
        deployment_terminal_option: Some(signal_lojix::DeploymentTerminal::Failed(
            signal_lojix::DeploymentFailure {
                deployment_failure_stage: signal_lojix::DeploymentFailureStage::Activate,
                deployment_terminal_reason:
                    signal_lojix::DeploymentTerminalReason::ActivationFailed,
                failure_evidence_option: None,
            },
        )),
    }
}

fn archive_responses() -> Vec<Response> {
    use meta_signal_lojix::{AppliedArchive, ArchiveRejectionReason, RejectedArchive};

    let database_marker = DatabaseMarker {
        commit_sequence: 11,
        state_digest: 5,
    };
    let mut responses = vec![Response::Archived(AppliedArchive {
        deployment_record: archived_record(),
        database_marker: database_marker.clone(),
    })];
    for archive_rejection_reason in [
        ArchiveRejectionReason::NodeUnknown,
        ArchiveRejectionReason::DeploymentUnknown,
        ArchiveRejectionReason::NodeMismatch,
        ArchiveRejectionReason::AlreadyTerminal,
        ArchiveRejectionReason::NoDurableJob,
        ArchiveRejectionReason::NotSameHostActivation,
        ArchiveRejectionReason::ActivationUnitHeld,
        ArchiveRejectionReason::ActivationUnitUnreadable,
        ArchiveRejectionReason::InternalError,
        ArchiveRejectionReason::DeploymentPipelineRunning,
    ] {
        responses.push(Response::ArchiveRejected(RejectedArchive {
            archive_rejection_reason,
            database_marker: database_marker.clone(),
        }));
    }
    responses
}

#[test]
fn archive_request_and_replies_cross_fresh_peer_bytes() {
    let query = archive_query();
    let sent = query.signalize().expect("signalize archive request");
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(received.restore().expect("restore archive request"), query);

    for response in archive_responses() {
        let sent = response.signalize().expect("signalize archive reply");
        let received = Signal::<Response>::from(sent.bytes().to_vec());
        assert_eq!(received.restore().expect("restore archive reply"), response);
    }
}

#[cfg(feature = "datom")]
#[test]
fn archive_request_and_replies_cross_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let budget = || Budget {
        remaining: 4_096,
        reader: ReaderBudget { remaining: 4_096 },
        depth: 0,
        maximum_depth: 256,
    };
    let client = meta_signal_lojix::ClientQuery::Archive(meta_signal_lojix::ArchiveRequest {
        cluster_name: "goldragon".into(),
        node_name: "ouranos".into(),
        deployment_identifier: 779,
    });
    let rendered = client.clone().datomize(vec![]).protosize().textualize();
    assert_eq!(rendered, "Archive.{ goldragon ouranos 779 }");
    let restored = Potential::<meta_signal_lojix::ClientQuery>::from(rendered)
        .actualize(&mut budget())
        .expect("restore client archive request");
    assert_eq!(restored, client);

    let query = archive_query();
    let rendered = query.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Query>::from(rendered)
        .actualize(&mut budget())
        .expect("restore archive request");
    assert_eq!(restored, query);

    for response in archive_responses() {
        let rendered = response.clone().datomize(vec![]).protosize().textualize();
        let restored = Potential::<Response>::from(rendered)
            .actualize(&mut budget())
            .expect("restore archive reply");
        assert_eq!(restored, response);
    }
}

fn archived_tag<T>(value: &T) -> u8
where
    T: for<'a> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'a>,
                rkyv::rancor::Error,
            >,
        >,
{
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(value).expect("archive value");
    bytes[bytes.len() - std::mem::size_of::<T::Archived>()]
}

#[test]
fn archive_is_appended_after_every_existing_request_and_reply() {
    use meta_signal_lojix::{ArchiveRejectionReason, ClientQuery};

    let unpin = meta_signal_lojix::UnpinRequest {
        cluster_name: "goldragon".into(),
        node_name: "ouranos".into(),
        pin_label: "keep".into(),
    };
    assert_eq!(archived_tag(&Query::Unpin(unpin.clone())), 6);
    assert_eq!(archived_tag(&archive_query()), 7);
    assert_eq!(archived_tag(&ClientQuery::Unpin(unpin)), 6);
    let Query::Archive(request) = archive_query() else {
        unreachable!()
    };
    assert_eq!(archived_tag(&ClientQuery::Archive(request)), 7);

    let database_marker = DatabaseMarker {
        commit_sequence: 1,
        state_digest: 2,
    };
    let retired = Response::Retired(meta_signal_lojix::AppliedRetire {
        generation_identifier: 3,
        generation_slot: signal_lojix::GenerationSlot::Recent,
        database_marker,
    });
    assert_eq!(archived_tag(&retired), 14);
    let tags: Vec<u8> = archive_responses().iter().map(archived_tag).collect();
    assert_eq!(tags, [vec![15], vec![16; 10]].concat());

    let reasons = [
        ArchiveRejectionReason::NodeUnknown,
        ArchiveRejectionReason::DeploymentUnknown,
        ArchiveRejectionReason::NodeMismatch,
        ArchiveRejectionReason::AlreadyTerminal,
        ArchiveRejectionReason::NoDurableJob,
        ArchiveRejectionReason::NotSameHostActivation,
        ArchiveRejectionReason::ActivationUnitHeld,
        ArchiveRejectionReason::ActivationUnitUnreadable,
        ArchiveRejectionReason::InternalError,
        ArchiveRejectionReason::DeploymentPipelineRunning,
    ];
    let tags: Vec<u8> = reasons.iter().map(archived_tag).collect();
    assert_eq!(tags, (0..10).collect::<Vec<u8>>());
}

const OURANOS_CLOSURE: &str =
    "/nix/store/04s8ri8h4nvx9ny1k75yfz5zqh1l1ad0-nixos-system-ouranos-27.05.20261201.c555305";

fn reconcile_request() -> meta_signal_lojix::ReconcileRequest {
    meta_signal_lojix::ReconcileRequest {
        cluster_name: "goldragon".into(),
        node_name: "ouranos".into(),
        deployment_identifier: 1075,
        closure_path: OURANOS_CLOSURE.into(),
        deployment_transport: signal_lojix::DeploymentTransport {
            nix_store_uri: "ssh-ng://root@ouranos.goldragon.criome".into(),
            ssh_destination: "root@ouranos.goldragon.criome".into(),
        },
        node_observation_source: meta_signal_lojix::NodeObservationSource {
            running_system_link: "/run/current-system".into(),
            system_profile_link: "/nix/var/nix/profiles/system".into(),
            boot_loader_directory: "/boot/loader".into(),
            firmware_variable_directory: "/sys/firmware/efi/efivars".into(),
            home_link_vector: vec![meta_signal_lojix::HomeLink {
                user_name: "li".into(),
                home_link_path: "/home/li/.local/state/home-manager/gcroots/current-home".into(),
            }],
        },
    }
}

fn reconcile_query() -> Query {
    Query::Reconcile(reconcile_request())
}

fn node_observation() -> meta_signal_lojix::NodeObservation {
    use meta_signal_lojix::{BootSelection, HomeObservation, HomeReading, LinkReading};

    meta_signal_lojix::NodeObservation {
        running_system: LinkReading::Closure,
        system_profile: LinkReading::Other(
            "/nix/store/0000000000000000000000000000000a-nixos-system-ouranos-previous".into(),
        ),
        boot_selection: BootSelection {
            loader_default_entry_option: Some("nixos-generation-41.conf".into()),
            firmware_default_entry_option: None,
            firmware_one_shot_entry_option: Some("Linux Boot Manager".into()),
            selected_system: LinkReading::Unreadable("loader entry missing".into()),
        },
        home_observation_vector: vec![
            HomeObservation {
                user_name: "li".into(),
                home_reading: HomeReading::Embedded("/nix/store/h1-home-manager-generation".into()),
            },
            HomeObservation {
                user_name: "ada".into(),
                home_reading: HomeReading::NotEmbedded(
                    "/nix/store/h2-home-manager-generation".into(),
                ),
            },
            HomeObservation {
                user_name: "bob".into(),
                home_reading: HomeReading::Unreadable("permission denied".into()),
            },
        ],
    }
}

fn reconciled_generation() -> signal_lojix::Generation {
    signal_lojix::Generation {
        generation_identifier: 42,
        deployment_identifier: 1075,
        cluster_name: "goldragon".into(),
        node_name: "ouranos".into(),
        generation_artifact: signal_lojix::GenerationArtifact::CompleteHost,
        activation_effect: signal_lojix::ActivationEffect::LiveActivation,
        generation_slot: signal_lojix::GenerationSlot::Current,
        closure_path_option: Some(OURANOS_CLOSURE.into()),
        immutable_revision_option: None,
    }
}

fn reconcile_responses() -> Vec<Response> {
    use meta_signal_lojix::{
        AppliedReconciliation, ReconcileRejectionReason, RejectedReconciliation,
    };

    let database_marker = DatabaseMarker {
        commit_sequence: 12,
        state_digest: 6,
    };
    let mut responses = vec![Response::Reconciled(AppliedReconciliation {
        deployment_record: archived_record(),
        generation: reconciled_generation(),
        node_observation: node_observation(),
        generation_identifier_vector: vec![41],
        database_marker: database_marker.clone(),
    })];
    for (reconcile_rejection_reason, observed) in [
        (ReconcileRejectionReason::NodeUnknown, false),
        (ReconcileRejectionReason::DeploymentUnknown, false),
        (ReconcileRejectionReason::NodeMismatch, false),
        (ReconcileRejectionReason::NotLiveActivation, false),
        (ReconcileRejectionReason::GenerationRecorded, false),
        (ReconcileRejectionReason::DeploymentInFlight, false),
        (ReconcileRejectionReason::ObservationSourceInvalid, false),
        (ReconcileRejectionReason::NodeUnreadable, true),
        (ReconcileRejectionReason::ClosureNotLive, true),
        (ReconcileRejectionReason::InternalError, false),
        (ReconcileRejectionReason::ClosureUnbound, false),
        (ReconcileRejectionReason::DeploymentSuperseded, false),
    ] {
        responses.push(Response::ReconcileRejected(RejectedReconciliation {
            reconcile_rejection_reason,
            node_observation_option: observed.then(node_observation),
            database_marker: database_marker.clone(),
        }));
    }
    responses
}

#[test]
fn reconcile_request_and_replies_cross_fresh_peer_bytes() {
    let query = reconcile_query();
    let sent = query.signalize().expect("signalize reconcile request");
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(
        received.restore().expect("restore reconcile request"),
        query
    );

    for response in reconcile_responses() {
        let sent = response.signalize().expect("signalize reconcile reply");
        let received = Signal::<Response>::from(sent.bytes().to_vec());
        assert_eq!(
            received.restore().expect("restore reconcile reply"),
            response
        );
    }
}

#[cfg(feature = "datom")]
#[test]
fn reconcile_request_and_replies_cross_datom() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Protosizable, ReaderBudget, Textualizable};

    let budget = || Budget {
        remaining: 4_096,
        reader: ReaderBudget { remaining: 4_096 },
        depth: 0,
        maximum_depth: 256,
    };
    let text = "Reconcile.{ goldragon ouranos 1075 /nix/store/04s8ri8h4nvx9ny1k75yfz5zqh1l1ad0-nixos-system-ouranos-27.05.20261201.c555305 { ssh-ng://root@ouranos.goldragon.criome root@ouranos.goldragon.criome } { /run/current-system /nix/var/nix/profiles/system /boot/loader /sys/firmware/efi/efivars [ { li /home/li/.local/state/home-manager/gcroots/current-home } ] } }";
    let client = meta_signal_lojix::ClientQuery::Reconcile(reconcile_request());
    let rendered = client.clone().datomize(vec![]).protosize().textualize();
    // The encoder wraps a long record one field to a line.
    let wrapped = "Reconcile.{ goldragon\n            ouranos\n            1075\n            /nix/store/04s8ri8h4nvx9ny1k75yfz5zqh1l1ad0-nixos-system-ouranos-27.05.20261201.c555305\n            { ssh-ng://root@ouranos.goldragon.criome root@ouranos.goldragon.criome }\n            { /run/current-system\n              /nix/var/nix/profiles/system\n              /boot/loader\n              /sys/firmware/efi/efivars\n              [ { li /home/li/.local/state/home-manager/gcroots/current-home } ] } }";
    assert_eq!(rendered, wrapped);
    let restored = Potential::<meta_signal_lojix::ClientQuery>::from(text.to_string())
        .actualize(&mut budget())
        .expect("restore client reconcile request");
    assert_eq!(restored, client);

    let query = reconcile_query();
    let rendered = query.clone().datomize(vec![]).protosize().textualize();
    let restored = Potential::<Query>::from(rendered)
        .actualize(&mut budget())
        .expect("restore reconcile request");
    assert_eq!(restored, query);

    for response in reconcile_responses() {
        let rendered = response.clone().datomize(vec![]).protosize().textualize();
        let restored = Potential::<Response>::from(rendered)
            .actualize(&mut budget())
            .expect("restore reconcile reply");
        assert_eq!(restored, response);
    }
}

#[test]
fn reconcile_is_appended_after_every_existing_request_and_reply() {
    use meta_signal_lojix::{ClientQuery, ReconcileRejectionReason};

    assert_eq!(archived_tag(&archive_query()), 7);
    assert_eq!(archived_tag(&reconcile_query()), 8);
    assert_eq!(
        archived_tag(&ClientQuery::Reconcile(reconcile_request())),
        8
    );

    let tags: Vec<u8> = reconcile_responses().iter().map(archived_tag).collect();
    assert_eq!(tags, [vec![17], vec![18; 12]].concat());

    let reasons = [
        ReconcileRejectionReason::NodeUnknown,
        ReconcileRejectionReason::DeploymentUnknown,
        ReconcileRejectionReason::NodeMismatch,
        ReconcileRejectionReason::NotLiveActivation,
        ReconcileRejectionReason::GenerationRecorded,
        ReconcileRejectionReason::DeploymentInFlight,
        ReconcileRejectionReason::ObservationSourceInvalid,
        ReconcileRejectionReason::NodeUnreadable,
        ReconcileRejectionReason::ClosureNotLive,
        ReconcileRejectionReason::InternalError,
        ReconcileRejectionReason::ClosureUnbound,
        ReconcileRejectionReason::DeploymentSuperseded,
    ];
    let tags: Vec<u8> = reasons.iter().map(archived_tag).collect();
    assert_eq!(tags, (0..12).collect::<Vec<u8>>());
    assert_eq!(archived_tag(&ReconcileRejectionReason::ClosureUnbound), 10);
    assert_eq!(
        archived_tag(&ReconcileRejectionReason::DeploymentSuperseded),
        11
    );
}

#[test]
fn archived_proposal_query_carries_the_exact_authored_document() {
    let Query::Deploy(previous) = deployment_with_secret_reference() else {
        unreachable!()
    };
    let request = Query::DeployProposal(meta_signal_lojix::HorizonDeploySubmission {
        deploy_submission: previous.deploy_submission,
        horizon_proposal_text:
            "{ { [] { internal.invalid [] } } { fixture [] [] [] [] { Max [] [] [] } } }\n".into(),
    });
    let sent = request.signalize().expect("archive deploy proposal");
    let received = Signal::<Query>::from(sent.bytes().to_vec());
    assert_eq!(
        received.restore().expect("restore deploy proposal"),
        request
    );
}
