//! Flow owns the policy; Codex's config map is only the private wire adapter.
//! A successful resume is not evidence of a changed config: 0.171.0 ignores
//! config overrides on a loaded, subscribed thread.
use crate::codex::{CodexAdapter, CodexAdapterUnavailable, SelectsCodexEndpoint};
use crate::live::HoldsLiveValue;
use crate::store::codex_tool_policy::HoldsCodexToolPolicy;
use meta_signal_flow::{CodexToolPolicy, ConnectorId};
use serde_json::{Map, Value, json};
use signal_flow::Address;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ConnectorGrant(String);

pub(crate) trait ChecksConnectorId: Sized {
    fn from_connector(id: &ConnectorId) -> Option<Self>;
}

impl ChecksConnectorId for ConnectorGrant {
    fn from_connector(id: &ConnectorId) -> Option<Self> {
        // Connector ids are values, never dotted override paths or a
        // reserved Apps table name. Reject empty, alias and malformed ids.
        let suffix = id.0.strip_prefix("connector_")?;
        (!suffix.is_empty()
            && suffix.len() <= 127
            && suffix
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'))
        .then(|| Self(id.0.clone()))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum NativeToolPolicy {
    #[default]
    None,
    Connector(ConnectorGrant),
}

impl TryFrom<CodexToolPolicy> for NativeToolPolicy {
    type Error = PolicyFailure;

    fn try_from(value: CodexToolPolicy) -> Result<Self, Self::Error> {
        match value {
            CodexToolPolicy::NoGrant => Ok(Self::None),
            CodexToolPolicy::Connector(id) => ConnectorGrant::from_connector(&id)
                .map(Self::Connector)
                .ok_or(PolicyFailure::StoredPolicy),
            CodexToolPolicy::Plugin(_) => Err(PolicyFailure::StoredPolicy),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PolicyFailure {
    #[error("the permaflow has no readable, supported stored Codex tool policy")]
    StoredPolicy,
    #[error("Codex did not return a complete, unambiguous per-thread catalog projection")]
    IncompleteReadback,
    #[error("the loaded Codex thread does not match the four required feature gates")]
    FeatureMismatch,
    #[error("the native Codex catalog exposes a connector outside the grant")]
    UnexpectedConnector,
    #[error("the one granted connector is not callable in the native Codex catalog")]
    ConnectorNotCallable,
    #[error("the configured Codex argv tail could bypass server-owned catalog policy")]
    UncheckedHarnessFlags,
}

pub(crate) trait ProjectsNativeToolPolicy {
    fn gates(&self) -> [(&'static str, bool); 4];
    fn write_config(&self, map: &mut Map<String, Value>);
    fn resume_params(&self, params: &mut Value);
    fn verify(
        &self,
        thread: &str,
        ask: impl FnMut(&str, Value) -> Result<Value, CodexAdapterUnavailable>,
    ) -> Result<(), CodexAdapterUnavailable>;
}

impl ProjectsNativeToolPolicy for NativeToolPolicy {
    // These are the only Codex keys this policy owns. The ordinary leave-outs,
    // built-in tools, sandbox, and permissions are not part of this map.
    fn gates(&self) -> [(&'static str, bool); 4] {
        [
            ("apps", matches!(self, Self::Connector(_))),
            ("plugins", false),
            ("remote_plugin", false),
            ("tool_suggest", false),
        ]
    }

    fn write_config(&self, map: &mut Map<String, Value>) {
        for (name, enabled) in self.gates() {
            map.insert(format!("features.{name}"), json!(enabled));
        }
        let mut apps = Map::from_iter([("_default".into(), json!({ "enabled": false }))]);
        if let Self::Connector(grant) = self {
            apps.insert(grant.0.clone(), json!({ "enabled": true }));
        }
        map.insert("apps".into(), Value::Object(apps));
    }

    fn resume_params(&self, params: &mut Value) {
        let mut config = Map::new();
        self.write_config(&mut config);
        params["config"] = Value::Object(config);
    }

    /// A per-thread feature query witnesses the retained session layers, and
    /// app/installed projects effective callable tools, not backend discovery.
    /// The same subscription that passed the check remains held through the
    /// caller's submit or native TUI attachment.
    fn verify(
        &self,
        thread: &str,
        mut ask: impl FnMut(&str, Value) -> Result<Value, CodexAdapterUnavailable>,
    ) -> Result<(), CodexAdapterUnavailable> {
        let gates = self.gates();
        let mut held = BTreeMap::new();
        let mut cursor: Option<String> = None;
        let mut complete = false;
        for _ in 0..8 {
            let response = ask(
                "experimentalFeature/list",
                json!({
                    "threadId": thread, "limit": 256, "cursor": cursor,
                }),
            )?;
            let rows = response["data"]
                .as_array()
                .ok_or(PolicyFailure::IncompleteReadback)?;
            for row in rows {
                let name = row["name"]
                    .as_str()
                    .ok_or(PolicyFailure::IncompleteReadback)?;
                if let Some((gate, _)) = gates.iter().find(|(gate, _)| *gate == name) {
                    let enabled = row["enabled"]
                        .as_bool()
                        .ok_or(PolicyFailure::IncompleteReadback)?;
                    if held.insert(*gate, enabled).is_some() {
                        return Err(PolicyFailure::IncompleteReadback.into());
                    }
                }
            }
            let next = match &response["nextCursor"] {
                Value::Null => None,
                Value::String(next) if !next.is_empty() && Some(next) != cursor.as_ref() => {
                    Some(next.clone())
                }
                _ => return Err(PolicyFailure::IncompleteReadback.into()),
            };
            if next.is_none() {
                complete = true;
                break;
            }
            cursor = next;
        }
        if !complete {
            return Err(PolicyFailure::IncompleteReadback.into());
        }
        if gates
            .iter()
            .any(|(name, enabled)| held.get(name) != Some(enabled))
        {
            return Err(PolicyFailure::FeatureMismatch.into());
        }
        let Self::Connector(grant) = self else {
            return Ok(());
        };
        let response = ask(
            "app/installed",
            json!({ "threadId": thread, "forceRefresh": true }),
        )?;
        let apps = response["apps"]
            .as_array()
            .ok_or(PolicyFailure::IncompleteReadback)?;
        let mut found = false;
        for app in apps {
            let id = app["id"]
                .as_str()
                .ok_or(PolicyFailure::IncompleteReadback)?;
            let enabled = app["enabled"]
                .as_bool()
                .ok_or(PolicyFailure::IncompleteReadback)?;
            let callable = app["callable"]
                .as_bool()
                .ok_or(PolicyFailure::IncompleteReadback)?;
            if id == grant.0 && callable && enabled {
                if found {
                    return Err(PolicyFailure::IncompleteReadback.into());
                }
                found = true;
            } else if id != grant.0 && (enabled || callable) {
                return Err(PolicyFailure::UnexpectedConnector.into());
            }
        }
        if !found {
            return Err(PolicyFailure::ConnectorNotCallable.into());
        }
        Ok(())
    }
}

pub(crate) trait CodexForAddress {
    fn codex_for(
        &self,
        model: &str,
        address: &Address,
    ) -> Result<CodexAdapter, CodexAdapterUnavailable>;
}

impl CodexForAddress for crate::RunningNexus {
    fn codex_for(
        &self,
        model: &str,
        address: &Address,
    ) -> Result<CodexAdapter, CodexAdapterUnavailable> {
        let policy = self
            .store
            .codex_tool_policy(address)
            .map_err(|_| PolicyFailure::StoredPolicy)?;
        let mut adapter = self.codex_endpoints.current().adapter_for(model)?;
        adapter.tool_policy = Some(policy.try_into()?);
        Ok(adapter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant(id: &str) -> NativeToolPolicy {
        NativeToolPolicy::Connector(
            ConnectorGrant::from_connector(&ConnectorId(id.into())).unwrap(),
        )
    }

    fn features(policy: &NativeToolPolicy) -> Value {
        json!({
            "data": policy.gates().into_iter().map(|(name, enabled)| json!({
                "name": name, "enabled": enabled
            })).collect::<Vec<_>>(),
            "nextCursor": null,
        })
    }

    #[test]
    fn policy_has_one_positive_connector_and_keeps_unrelated_settings() {
        let mut config = Map::from_iter([
            ("skills.include_instructions".into(), json!(false)),
            ("web_search".into(), json!("live")),
        ]);
        let id = "connector_a-b";
        grant(id).write_config(&mut config);
        assert_eq!(config["features.apps"], true);
        assert_eq!(config["features.plugins"], false);
        assert_eq!(config["features.remote_plugin"], false);
        assert_eq!(config["features.tool_suggest"], false);
        assert_eq!(config["web_search"], "live");
        assert_eq!(config["skills.include_instructions"], false);
        assert_eq!(
            config["apps"],
            json!({
                "_default": {"enabled": false}, (id): {"enabled": true},
            })
        );
        NativeToolPolicy::None.write_config(&mut config);
        assert_eq!(config["features.apps"], false);
        assert_eq!(config["apps"], json!({"_default": {"enabled": false}}));
        for id in [
            "_default",
            "connector_",
            "connector_a.plugins",
            "connector_a/b",
            "connector_ x",
        ] {
            assert!(ConnectorGrant::from_connector(&ConnectorId(id.into())).is_none());
        }
    }

    #[test]
    fn loaded_resume_kept_old_settings_is_not_a_revocation_receipt() {
        let old = grant("connector_a");
        let result = NativeToolPolicy::None.verify("a", |method, params| {
            assert_eq!(method, "experimentalFeature/list");
            assert_eq!(params["threadId"], "a");
            Ok(features(&old))
        });
        assert!(matches!(
            result,
            Err(CodexAdapterUnavailable::ToolPolicy(
                PolicyFailure::FeatureMismatch
            ))
        ));
    }

    #[test]
    fn callable_native_catalog_is_checked_even_if_feature_bits_match() {
        let policy = grant("connector_a");
        for (secondary, accepted) in [(false, true), (true, false)] {
            let response =
                policy.verify("a", |method, _| ToolReply::new(method, &policy, secondary));
            assert_eq!(response.is_ok(), accepted);
        }
    }

    struct ToolReply;
    impl ToolReply {
        fn new(
            method: &str,
            policy: &NativeToolPolicy,
            secondary: bool,
        ) -> Result<Value, CodexAdapterUnavailable> {
            Ok(match method {
                "experimentalFeature/list" => features(policy),
                "app/installed" => json!({"apps": [
                    {"id": "connector_a", "enabled": true, "callable": true},
                    {"id": "connector_b", "enabled": secondary, "callable": secondary},
                ]}),
                other => panic!("unexpected request {other}"),
            })
        }
    }
}
