//! An effort is the harness's own spelling, carried as written at model and permaflow scope.
use meta_signal_flow::{
    Change, ConfigurationChange, ConfigureModel, ConfigureRefusal, Effort, Input, Model,
    ModelEffort, Native, Output,
};

fn spellings() -> Vec<(Model, Effort)> {
    let models = [
        Model::Fable,
        Model::Opus,
        Model::Sonnet,
        Model::Haiku,
        Model::Astra,
        Model::Sol,
        Model::Luna,
        Model::Terra,
    ];
    let words = [
        "low",
        "medium",
        "high",
        "xhigh",
        "max",
        "ultra",
        "deliberate",
    ];
    let mut values = Vec::new();
    for model in models {
        for word in words {
            values.push((model.clone(), Effort::Native(word.to_string())));
        }
        values.push((model, Effort::Default));
    }
    values
}

#[test]
fn every_spelling_round_trips_for_model_and_permaflow_configuration() {
    use rkyv::rancor::Error;

    for (model, effort) in spellings() {
        let input = Input::Configure(ConfigurationChange::ModelEffort(ModelEffort {
            model,
            effort: effort.clone(),
        }));
        let bytes = rkyv::to_bytes::<Error>(&input).unwrap();
        assert_eq!(rkyv::from_bytes::<Input, Error>(&bytes).unwrap(), input);

        // Permaflow declarations and Amend carry the same Effort.
        let permaflow_effort = Change::Effort(effort.clone());
        let bytes = rkyv::to_bytes::<Error>(&permaflow_effort).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Change, Error>(&bytes).unwrap(),
            permaflow_effort
        );
    }
}

#[test]
fn models_take_any_native_id_and_the_configure_refusals_round_trip_on_the_wire() {
    use rkyv::rancor::Error;

    // Models is the one list of native ids: any id is a well-formed change.
    let configure = Input::Configure(ConfigurationChange::Models(vec![ConfigureModel {
        model: Model::Opus,
        native: Native("vendor:unknown:model-id".to_string()),
    }]));
    let bytes = rkyv::to_bytes::<Error>(&configure).unwrap();
    assert_eq!(rkyv::from_bytes::<Input, Error>(&bytes).unwrap(), configure);

    let output = Output::ConfigureRefused(ConfigureRefusal::RememberingDepthRefused);
    let bytes = rkyv::to_bytes::<Error>(&output).unwrap();
    assert_eq!(rkyv::from_bytes::<Output, Error>(&bytes).unwrap(), output);
}

#[cfg(feature = "datom")]
#[test]
fn native_efforts_have_concrete_datoms() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};

    let budget = || Budget {
        remaining: 16384,
        reader: ReaderBudget::try_from(16384).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    for (model, effort) in [
        ("Fable", "Native.low"),
        ("Opus", "Native.xhigh"),
        ("Sonnet", "Native.max"),
        ("Haiku", "Native.medium"),
        ("Astra", "Native.ultra"),
        ("Sol", "Native.deliberate"),
        ("Luna", "Default"),
        ("Terra", "Native.high"),
    ] {
        for change in [
            format!("ModelEffort.{{ {model} {effort} }}"),
            format!("Amend.{{ {{ Direction System }} Effort.{effort} }}"),
        ] {
            let input = format!("Configure.{change}");
            let parsed = Potential::<Input>::from(input.as_str())
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(parsed.datomize(vec![]).protosize().compact(), input);
        }
    }

    // The typed per-model levels are gone: a model-qualified word is no Effort.
    for invalid in ["Fable.Low", "Opus.ExtraHigh", "Astra.Ultra", "Native"] {
        let input = format!("Configure.ModelEffort.{{ Astra {invalid} }}");
        assert!(
            Potential::<Input>::from(input.as_str())
                .actualize(&mut budget())
                .is_err(),
            "{input}"
        );
    }
}
