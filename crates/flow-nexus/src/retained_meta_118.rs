//! The direct meta entrance for meta 0.118, the meta contract Flow 0.78
//! spoke. Its greeting selects its own reader and writer: meta 0.118 greets
//! with the digest of its own Ethos text alone, and meta 0.119 with its text
//! and the ordinary text it nests, so the two never greet as one.
//!
//! Meta 0.118 is built on the frozen flow-ethos of Flow 0.79
//! (`flow-ethos-before-harness-features`) and on signal-flow 0.81, so each of
//! its types is a different Rust type from the current one, even where the
//! two declare it identically. Its Ethos text is meta 0.119's but for the
//! declarations that name a leave-out, a Codex tool group or a harness, and
//! signal-flow 0.81's is the current one's but for the leave-out, its
//! refusal, and the send acceptance, which named the cursor of its admission
//! where the current one names its delivery id. A payload whose whole type
//! tree is declared identically at both pins crosses by its archive (`cross!`),
//! whatever flow-ethos type it holds, since an archive is the layout of the
//! declaration alone. A payload whose tree holds a changed declaration is
//! projected, field by field and variant by variant, down to the changed
//! type and no further:
//!
//! - a leave-out is a closed enum on the old wire and a feature name now: an
//!   old variant's own name is the feature name, with the `Codex` prefix of
//!   the six Codex leave-outs dropped, as the other retained wires read it;
//!   a current name no old variant is written for has no old spelling, and
//!   the reply that holds it is not written;
//! - `Configure.Harness` and `Remove.Harness` of 0.118 are `HarnessProfile`
//!   now; the Codex tool group a 0.118 peer declares, removes, adds or
//!   removes as an element has no current counterpart, and the request is
//!   refused before any effect, as the `CodexToolGroups` read is;
//! - a current `Harness` declaration and `HarnessDeclarations` have no 0.118
//!   spelling and are not written;
//! - an accepted outcome's cursor is its delivery id, the cursor its
//!   admission always had.
//!
//! The test `the_meta_0_118_entrance_differs_only_in_the_declared_changes`
//! pins both texts to exactly those declarations, so a later change to
//! either is seen before any payload is misread.

use crate::incumbent_meta::translate_variants;
use crate::retained_ordinary::{
    ProjectsToCurrent, ProjectsToOld, WordsProjectionFailure, project_type,
};
use ::retained_meta_118 as old;
use meta_signal_flow as current;
use rkyv::rancor::Error;

/// A value whose type tree is declared identically at both pins, carried
/// across by its archive. The two pins' flow-ethos types are different Rust
/// types, so the value is restored as the other pin's type from the bytes of
/// its own: an archive is the layout of the declaration, which is the same.
macro_rules! cross {
    ($value:expr) => {
        rkyv::from_bytes::<_, Error>(&rkyv::to_bytes::<Error>($value)?)?
    };
}

// One old type and the current type of its declaration, projected in the
// direction its entrance needs (`inputs`, `outputs` or `both`, as
// `project_type!` reads them), where only the named fields or variants hold a
// changed declaration:
//   struct  the named fields, the same on both sides: `typed` ones by the
//           projection of their type, `crossed` ones by archive;
//   enum    `unit` variants, `typed` and `crossed` tuple variants both sides
//           declare, `old_only` and `cur_only` variants one side declares,
//           and optional `renamed: [old => current]` variants the two sides
//           declare under different names, their payload crossed.
// Every field and variant of the matched side is placed: there is no
// catch-all, so one added to either declaration does not compile until it is.
macro_rules! project_crossing {
    (inputs; $($shape:tt)*) => {
        project_crossing!(@current $($shape)*);
    };
    (outputs; $($shape:tt)*) => {
        project_crossing!(@old $($shape)*);
    };
    (both; $($shape:tt)*) => {
        project_crossing!(@current $($shape)*);
        project_crossing!(@old $($shape)*);
    };

    (@current struct $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
    }) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $om::$on {
            type Current = $cm::$cn;
            fn to_current(
                &self,
            ) -> Result<$cm::$cn, $crate::retained_ordinary::ProjectionFailure> {
                Ok($cm::$cn {
                    $($typed: $crate::retained_ordinary::ProjectsToCurrent::to_current(&self.$typed)?,)*
                    $($crossed: cross!(&self.$crossed),)*
                })
            }
        }
    };
    (@old struct $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
    }) => {
        impl $crate::retained_ordinary::ProjectsToOld<$om::$on> for $cm::$cn {
            fn to_old(
                &self,
            ) -> Result<$om::$on, $crate::retained_ordinary::ProjectionFailure> {
                Ok($om::$on {
                    $($typed: $crate::retained_ordinary::ProjectsToOld::to_old(&self.$typed)?,)*
                    $($crossed: cross!(&self.$crossed),)*
                })
            }
        }
    };

    (@current enum $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        unit: [$($unit:ident),* $(,)?];
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
        old_only: [$($old_only:ident),* $(,)?];
        cur_only: [$($cur_only:ident),* $(,)?];
        $(renamed: [$($renamed_old:ident => $renamed_cur:ident),* $(,)?];)?
    }) => {
        impl $crate::retained_ordinary::ProjectsToCurrent for $om::$on {
            type Current = $cm::$cn;
            fn to_current(
                &self,
            ) -> Result<$cm::$cn, $crate::retained_ordinary::ProjectionFailure> {
                Ok(match self {
                    $($om::$on::$unit => $cm::$cn::$unit,)*
                    $($om::$on::$typed(body) => $cm::$cn::$typed(
                        $crate::retained_ordinary::ProjectsToCurrent::to_current(body)?,
                    ),)*
                    $($om::$on::$crossed(body) => $cm::$cn::$crossed(cross!(body)),)*
                    $($($om::$on::$renamed_old(body) => $cm::$cn::$renamed_cur(cross!(body)),)*)?
                    $($om::$on::$old_only { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($on), ".", stringify!($old_only)),
                        ),
                    ),)*
                })
            }
        }
    };
    (@old enum $om:ident :: $on:ident => $cm:ident :: $cn:ident {
        unit: [$($unit:ident),* $(,)?];
        typed: [$($typed:ident),* $(,)?];
        crossed: [$($crossed:ident),* $(,)?];
        old_only: [$($old_only:ident),* $(,)?];
        cur_only: [$($cur_only:ident),* $(,)?];
        $(renamed: [$($renamed_old:ident => $renamed_cur:ident),* $(,)?];)?
    }) => {
        impl $crate::retained_ordinary::ProjectsToOld<$om::$on> for $cm::$cn {
            fn to_old(
                &self,
            ) -> Result<$om::$on, $crate::retained_ordinary::ProjectionFailure> {
                Ok(match self {
                    $($cm::$cn::$unit => $om::$on::$unit,)*
                    $($cm::$cn::$typed(body) => $om::$on::$typed(
                        $crate::retained_ordinary::ProjectsToOld::to_old(body)?,
                    ),)*
                    $($cm::$cn::$crossed(body) => $om::$on::$crossed(cross!(body)),)*
                    $($($cm::$cn::$renamed_cur(body) => $om::$on::$renamed_old(cross!(body)),)*)?
                    $($cm::$cn::$cur_only { .. } => return Err(
                        $crate::retained_ordinary::ProjectionFailure::NoOldReply(
                            concat!(stringify!($cn), ".", stringify!($cur_only)),
                        ),
                    ),)*
                })
            }
        }
    };
}

pub(super) trait ReadsMeta118Request {
    fn read_meta_118_request(&self) -> Result<current::Input, String>;
}

impl ReadsMeta118Request for [u8] {
    fn read_meta_118_request(&self) -> Result<current::Input, String> {
        use current::Input as To;
        use old::Input as From;
        let input = rkyv::from_bytes::<From, Error>(self).map_err(|error| error.to_string())?;
        // Configure and Remove hold a leave-out or a harness declaration, so
        // each is projected to its current spelling; a Codex tool group has
        // none, and CodexToolGroups has no current read: all three are
        // refused before any effect. Every other input crosses whole.
        Ok(translate_variants!(&input, From => To via to_current in "meta 0.118";
            empty: [
                Configuration, ReadSendOutcomes, ObserveLegacyArchive, ObserveConfiguration, Hold,
                Resume, SocketLinkConfiguration, Faculties,
            ];
            typed: [Configure, Remove];
            payload: [
                InspectModelEffort, ConsumeReset, RegisterFlow, MetaBindExisting, Restart,
                TypeMessage, Vet, Command, ResolvePeer, ReadEvents, ReadQueueDeliveries, Debug,
                ResolveQueueDelivery, Inspect, DebugDelivery, Rebind, Withdraw, SetState,
                CrystallizeNow, Renew, Close, Deliver, Unlock, Forget, HoldPermaflow,
                ReleasePermaflow, AbandonQueueDelivery, ReleaseParkedLaunches, ForceAssign,
                ConfigureSocketLink, Register,
            ];
            absent: [CodexToolGroups];
        ))
    }
}

pub(super) trait EncodesMeta118Reply {
    fn meta_118_reply(&self) -> Result<Vec<u8>, String>;
}

impl EncodesMeta118Reply for current::Output {
    fn meta_118_reply(&self) -> Result<Vec<u8>, String> {
        use current::Output as From;
        use old::Output as To;
        // A reply that holds a leave-out, a leave-out refusal, a harness
        // declaration or the send acceptance is projected, and fails where
        // the old wire has no word for what it holds; HarnessDeclarations
        // has no 0.118 spelling at all.
        let reply = translate_variants!(self, From => To via to_old in "meta 0.118";
            empty: [
                Vetted, Withdrawn, Unconfigured, Held, Resumed, ReadSendOutcomesRejected,
                InspectRejected,
            ];
            typed: [
                SendOutcomesRead, Configuration, Configured, Removed, ConfigureRefused, Inspected,
                DeliveryDebugged, Refused,
            ];
            payload: [
                ModelEffortInspected, ResetConsumed, FlowRegistered, BoundExisting, Restarted,
                MessageTyped, Commanded, PeerResolved, EventsRead, QueueDeliveriesRead,
                LegacyArchiveObserved, Debugged, QueueDeliveryResolved, Rebound, StateSet, Asked,
                Renewed, Closed, Delivered, Unlocked, Forgotten, PermaflowHeld, PermaflowReleased,
                QueueDeliveryAbandoned, ParkedLaunchesReleased, ForceAssigned,
                SocketLinkConfigured, SocketLinkConfiguration, Registered, ResetRejected,
                FlowRegistrationRejected, BindExistingRejected, RestartRefused, OrdinaryRefused,
                DeliveryRejected, CommandRejected, PeerResolutionRejected, ReadEventsRejected,
                ReadQueueDeliveriesRejected, ObserveLegacyArchiveRejected,
                ResolveQueueDeliveryRejected, RebindRejected, DebugDeliveryRejected,
                WithdrawRejected, RestartQueued, AbandonQueueDeliveryRejected,
                ParkedLaunchReleaseRejected, ForceAssignRejected, SocketLinkRefused,
                FacultyDirectory,
            ];
            absent: [HarnessDeclarations];
        );
        rkyv::to_bytes::<Error>(&reply)
            .map(|bytes| bytes.to_vec())
            .map_err(|error| error.to_string())
    }
}

// The types meta 0.118 declares itself whose tree holds a changed
// declaration, down to the leave-out. The Harness of 0.118 is a
// HarnessProfile now, and its CodexToolGroup stands in the slot of the
// current Harness declaration, which is a different type: the old group has
// no current counterpart, and the current declaration none in 0.118.
project_crossing!(both; enum old::ConfigurationChange => current::ConfigurationChange {
    unit: [];
    typed: [Metaflows, Permaflow, Amend];
    crossed: [
        ModelEffort, Models, Thresholds, HandoverPolicies, HandoverArchive, HandoverCount,
        PublicationDeadline, Nexus, SendServers, HarnessFlags, Investigation, DefaultMinutes,
        Heartbeat, ProtectedAddresses, Counters, RequestIdDraws, AnnouncementTries, HarnessHook,
        ContextWarningPolicy, HarnessHookEvents, Refresh, SuccessorRecoveryText,
        EndedTurnRetention, Rename, NextModel, NextCodexServer, DefaultCodexServer, Roles,
        Domains, PlainSendPriority
    ];
    old_only: [CodexToolGroup];
    cur_only: [Harness];
    renamed: [Harness => HarnessProfile];
});
project_crossing!(both; enum old::Removal => current::Removal {
    unit: [];
    typed: [];
    crossed: [Permaflow, Refresh, ContextWarning];
    old_only: [CodexToolGroup];
    cur_only: [Harness];
    renamed: [Harness => HarnessProfile];
});
project_crossing!(both; enum old::Element => current::Element {
    unit: [];
    typed: [LeaveOut];
    crossed: [SystemModule, PromptModule];
    old_only: [CodexToolGroup];
    cur_only: [];
});
project_crossing!(both; enum old::Change => current::Change {
    unit: [];
    typed: [Add, Remove];
    crossed: [Workspace, Purpose, Kind, Continuity, Effort, RefreshMode];
    old_only: [];
    cur_only: [];
});
project_crossing!(both; struct old::Amend_Data => current::Amend_Data {
    typed: [change];
    crossed: [address];
});
project_crossing!(both; struct old::ConfigureMetaflow => current::ConfigureMetaflow {
    typed: [leave_outs];
    crossed: [
        address, role, root_option, system_modules, prompt_modules, flow_kind, tool_set,
        continuity, refresh_mode, purpose, records, effort
    ];
});
project_type!(outputs; newtype old::ConfiguredMetaflows => current::ConfiguredMetaflows);
project_crossing!(outputs; struct old::ConfigurationSnapshot => current::ConfigurationSnapshot {
    typed: [configured_metaflows];
    crossed: [
        configured_nexus, configured_models, configured_thresholds, configured_handover_policies,
        configured_handover_archive, configured_handover_count,
        configured_publication_deadline, configured_send_servers, configured_harness_flags,
        configured_investigation, configured_default_minutes, configured_heartbeat,
        configured_protected_addresses, configured_counters, configured_request_id_draws,
        configured_announcement_tries, configured_harness_hook,
        configured_context_warning_policies, configured_harness_hook_events,
        successor_recovery_text, configured_ended_turn_retention, configured_model_efforts
    ];
});
// Every refusal of this declaration the current Nexus answers has an old
// spelling by name, an unknown feature by the leave-out of its name. The
// three Codex tool group refusals are the old wire's own and are never
// answered.
project_crossing!(outputs; enum old::ConfigureRefusal => current::ConfigureRefusal {
    unit: [
        StoreRefused, DuplicateEntry, CodexModelsOverlap, RequestIdDrawsRefused,
        AnnouncementTriesRefused, CurriculumUnavailable, EndedTurnRetentionRefused
    ];
    typed: [UnknownFeature];
    crossed: [
        ContextWarningConfigurationRefused, HandoverConfigurationRefused, TopicRefused,
        MinutesRefused, CountersRefused, UnknownPermaflow, UnknownModule, EffortModelMismatch,
        UndeclaredModelRange, UnknownFaculty, NameTaken, NameUnregistered, NameDiffers,
        VariantFixed
    ];
    old_only: [UnknownCodexToolGroup, CodexToolGroupNamed, CodexToolGroupNotForHarness];
    cur_only: [];
});
project_crossing!(outputs; struct old::Inspected_Data => current::Inspected_Data {
    typed: [visible_attempt_vector];
    crossed: [visible_metaflow, binding, lock_vector, restart_record_option, permaflow_hold];
});
project_crossing!(outputs; enum old::VisibleAttempt => current::VisibleAttempt {
    unit: [];
    typed: [Launch];
    crossed: [Queued, Reap, Handover];
    old_only: [];
    cur_only: [];
});
project_crossing!(outputs; struct old::DeliveryDebugged_Data => current::DeliveryDebugged_Data {
    typed: [delivery_snapshot];
    crossed: [receipt, read_by];
});
project_crossing!(outputs; enum old::Refused_Data => current::Refused_Data {
    unit: [];
    typed: [Unrenewed];
    crossed: [
        UnknownFlow, UnknownAddress, Harnessed, Unharnessed, Restarting, CapsuleRefused,
        StoreRefused, PermaflowHeld
    ];
    old_only: [];
    cur_only: [];
});
project_crossing!(outputs; struct old::VisibleSendOutcomeRecord => current::VisibleSendOutcomeRecord {
    typed: [visible_ordinary_send_outcome];
    crossed: [process_option, sent_by, address_option, request_digest];
});
project_crossing!(outputs; enum old::VisibleOrdinarySendOutcome => current::VisibleOrdinarySendOutcome {
    unit: [];
    typed: [Accepted];
    crossed: [Refused, PriorAdmission, Sent, Failed];
    old_only: [];
    cur_only: [];
});

/// The signal-flow 0.81 types whose tree holds a changed declaration, and the
/// current ones, down to the leave-out and the send acceptance.
mod signal_flow_types {
    use crate::retained_ordinary::{ProjectionFailure, ProjectsToOld, project_type};
    use crate::retained_signal_types::{
        project_feature_name, project_leave_out, project_leave_out_refusal,
    };
    use rkyv::rancor::Error;
    use signal_flow as current;

    project_leave_out!(signal_flow_081; [ClaudeAiConnectors, ConfiguredMcpServers, AgentTool, ExplorePlanAgents, FileTools, WorkflowTool, ScheduleWakeupTool, ReportFindingsTool, ListAgentsTool, CronTools, WebTools, DeferredTools, SkillTool, BundledSkills, ClaudeMd, GitInstructions, AttributionReminder, UserSettings, ToolSearch, BashTool, CodexSkillListing, CodexAgentsMd, CodexCollaborationMode, CodexEnvironmentContext, CodexPermissions, CodexDeveloperInstructions]);
    project_leave_out_refusal!(signal_flow_081);
    project_feature_name!(signal_flow_081);
    project_type!(both; newtype signal_flow_081::LeaveOuts => signal_flow::LeaveOuts);

    project_crossing!(outputs; struct signal_flow_081::LaunchAttempt => signal_flow::LaunchAttempt {
        typed: [launch_profile, prompt_delivery_intent_option, prompt_delivery_result_option];
        crossed: [
            launch_request_id, prompt_sha256, origin, launch_attempt_phase,
            native_launch_intent_option, native_launch_binding_option,
            registration_acknowledgement_option
        ];
    });
    project_crossing!(outputs; struct signal_flow_081::LaunchProfile => signal_flow::LaunchProfile {
        typed: [leave_outs_option];
        crossed: [
            launch_request_id, system_modules, prompt_modules, remembering, address, model_name,
            effort, flow_id_option, herdr_session_name, flow_kind, tool_set, instruction_prompt
        ];
    });
    project_crossing!(outputs; struct signal_flow_081::PromptDeliveryIntent => signal_flow::PromptDeliveryIntent {
        typed: [leave_outs];
        crossed: [
            launch_request_id, prompt_sha256, flow_id, native_session_id, harness_kind,
            model_name, effort, prompt_sha256_vector, parts_submitted, stops_reported,
            herdr_pane_binding, native_transcript_boundary
        ];
    });
    project_crossing!(outputs; enum signal_flow_081::PromptDeliveryResult => signal_flow::PromptDeliveryResult {
        unit: [];
        typed: [Ambiguous];
        crossed: [Observed];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; struct signal_flow_081::DeliverySnapshot => signal_flow::DeliverySnapshot {
        typed: [delivery_state];
        crossed: [delivery_cursor, delivery_id, request_id, sent_by, address];
    });
    project_crossing!(outputs; enum signal_flow_081::DeliveryState => signal_flow::DeliveryState {
        unit: [Queued, Attempting, Uncertain, Read, Withdrawn, Archived, Abandoned];
        typed: [Retryable];
        crossed: [Delivered, Failed];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::RetryCause => signal_flow::RetryCause {
        unit: [HistoryAbsent, HandOverRefused, OwnerResolvedAbsent];
        typed: [WakeRefused];
        crossed: [];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::RefreshRejection => signal_flow::RefreshRejection {
        unit: [NotAwake, Locked, CloseRefused, PersistenceRefused, HerdrUnavailable, Undeclared, SuccessorUnconfirmed];
        typed: [SuccessorRefused];
        crossed: [CallerNotCurrent];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::ReplaceRejection => signal_flow::ReplaceRejection {
        unit: [PredecessorAbsent, UnknownPredecessor, PredecessorStopped, Locked];
        typed: [LaunchRefused];
        crossed: [];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::StartRejection => signal_flow::StartRejection {
        unit: [
            LaunchRequestConflict, LaunchPersistenceRefused, IntentPersistenceRefused,
            OriginUnavailable, AddressAwake, Undeclared, ParkedLaunchDropped, StartRequired
        ];
        typed: [LeaveOutRefused];
        crossed: [
            CompositionRefused, MalformedHarnessFlags, NativeLaunchRefused, BindingRefused,
            RegistrationRefused, ContextRefused, HarnessSpawnRefused, ModelRefused, TopicRefused,
            ToolCatalogRefused
        ];
        old_only: [];
        cur_only: [];
    });
    project_crossing!(outputs; enum signal_flow_081::VisibleDeliveryState => signal_flow::VisibleDeliveryState {
        unit: [Queued, Attempting, Uncertain, Delivered, Read, Withdrawn, Archived, Abandoned];
        typed: [Retryable];
        crossed: [Failed];
        old_only: [];
        cur_only: [];
    });

    /// The old acceptance answered with the cursor of the delivery's
    /// admission, and the delivery id is that cursor: meta 0.118's cursor is
    /// the current delivery id, as it always was.
    impl ProjectsToOld<signal_flow_081::VisibleSendAcceptance> for signal_flow::VisibleSendAcceptance {
        fn to_old(&self) -> Result<signal_flow_081::VisibleSendAcceptance, ProjectionFailure> {
            Ok(signal_flow_081::VisibleSendAcceptance {
                request_id: cross!(&self.request_id),
                delivery_cursor: signal_flow_081::DeliveryCursor(self.delivery_id.0),
                visible_delivery_state: ProjectsToOld::to_old(&self.visible_delivery_state)?,
            })
        }
    }
}
