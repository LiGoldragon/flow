//! Model-scoped effort choices are independently configurable at model and permaflow scope.
extern crate retained_meta_118 as meta_signal_flow;
use meta_signal_flow::{
    AstraEffort, Change, ConfigurationChange, ConfigureModel, ConfigureRefusal, Effort,
    FableEffort, HaikuEffort, Input, LunaEffort, Model, ModelEffort, ModelEffortRange, Native,
    OpusEffort, Output, SolEffort, SonnetEffort, TerraEffort,
};

fn named_efforts() -> Vec<(Model, Effort)> {
    vec![
        (Model::Fable, Effort::Fable(FableEffort::Low)),
        (Model::Fable, Effort::Fable(FableEffort::Medium)),
        (Model::Fable, Effort::Fable(FableEffort::High)),
        (Model::Fable, Effort::Fable(FableEffort::ExtraHigh)),
        (Model::Fable, Effort::Fable(FableEffort::Max)),
        (Model::Opus, Effort::Opus(OpusEffort::Low)),
        (Model::Opus, Effort::Opus(OpusEffort::Medium)),
        (Model::Opus, Effort::Opus(OpusEffort::High)),
        (Model::Opus, Effort::Opus(OpusEffort::ExtraHigh)),
        (Model::Opus, Effort::Opus(OpusEffort::Max)),
        (Model::Sonnet, Effort::Sonnet(SonnetEffort::Low)),
        (Model::Sonnet, Effort::Sonnet(SonnetEffort::Medium)),
        (Model::Sonnet, Effort::Sonnet(SonnetEffort::High)),
        (Model::Sonnet, Effort::Sonnet(SonnetEffort::ExtraHigh)),
        (Model::Sonnet, Effort::Sonnet(SonnetEffort::Max)),
        (Model::Haiku, Effort::Haiku(HaikuEffort::Low)),
        (Model::Haiku, Effort::Haiku(HaikuEffort::Medium)),
        (Model::Haiku, Effort::Haiku(HaikuEffort::High)),
        (Model::Haiku, Effort::Haiku(HaikuEffort::ExtraHigh)),
        (Model::Haiku, Effort::Haiku(HaikuEffort::Max)),
        (Model::Astra, Effort::Astra(AstraEffort::Low)),
        (Model::Astra, Effort::Astra(AstraEffort::Medium)),
        (Model::Astra, Effort::Astra(AstraEffort::High)),
        (Model::Astra, Effort::Astra(AstraEffort::ExtraHigh)),
        (Model::Astra, Effort::Astra(AstraEffort::Max)),
        (Model::Astra, Effort::Astra(AstraEffort::Ultra)),
        (Model::Sol, Effort::Sol(SolEffort::Low)),
        (Model::Sol, Effort::Sol(SolEffort::Medium)),
        (Model::Sol, Effort::Sol(SolEffort::High)),
        (Model::Sol, Effort::Sol(SolEffort::ExtraHigh)),
        (Model::Sol, Effort::Sol(SolEffort::Max)),
        (Model::Sol, Effort::Sol(SolEffort::Ultra)),
        (Model::Luna, Effort::Luna(LunaEffort::Low)),
        (Model::Luna, Effort::Luna(LunaEffort::Medium)),
        (Model::Luna, Effort::Luna(LunaEffort::High)),
        (Model::Luna, Effort::Luna(LunaEffort::ExtraHigh)),
        (Model::Luna, Effort::Luna(LunaEffort::Max)),
        (Model::Terra, Effort::Terra(TerraEffort::Low)),
        (Model::Terra, Effort::Terra(TerraEffort::Medium)),
        (Model::Terra, Effort::Terra(TerraEffort::High)),
        (Model::Terra, Effort::Terra(TerraEffort::ExtraHigh)),
        (Model::Terra, Effort::Terra(TerraEffort::Max)),
        (Model::Terra, Effort::Terra(TerraEffort::Ultra)),
    ]
}

#[test]
fn every_model_scoped_effort_round_trips_for_model_and_permaflow_configuration() {
    use rkyv::rancor::Error;

    let mut values = named_efforts();
    values.push((Model::Astra, Effort::Default));
    for (model, effort) in values {
        let input = Input::Configure(ConfigurationChange::ModelEffort(ModelEffort {
            model,
            effort: effort.clone(),
        }));
        let bytes = rkyv::to_bytes::<Error>(&input).unwrap();
        assert_eq!(rkyv::from_bytes::<Input, Error>(&bytes).unwrap(), input);

        // Permaflow declarations and Amend carry the same retyped Effort.
        let permaflow_effort = Change::Effort(effort.clone());
        let bytes = rkyv::to_bytes::<Error>(&permaflow_effort).unwrap();
        assert_eq!(
            rkyv::from_bytes::<Change, Error>(&bytes).unwrap(),
            permaflow_effort
        );
    }
}

#[test]
fn model_effort_inspection_and_refusals_round_trip_on_the_wire() {
    use rkyv::rancor::Error;

    let inspect = Input::InspectModelEffort(Model::Astra);
    let bytes = rkyv::to_bytes::<Error>(&inspect).unwrap();
    assert_eq!(rkyv::from_bytes::<Input, Error>(&bytes).unwrap(), inspect);

    let range = ModelEffortRange {
        model: Model::Astra,
        native: Native("vendor:qualified:model-id".to_string()),
        effort_vector: vec![
            Effort::Astra(AstraEffort::Low),
            Effort::Astra(AstraEffort::Ultra),
        ],
    };
    assert!(
        range
            .effort_vector
            .iter()
            .all(|effort| !matches!(effort, Effort::Default))
    );
    let inspected = Output::ModelEffortInspected(range);
    let bytes = rkyv::to_bytes::<Error>(&inspected).unwrap();
    assert_eq!(
        rkyv::from_bytes::<Output, Error>(&bytes).unwrap(),
        inspected
    );

    for refusal in [
        ConfigureRefusal::EffortModelMismatch(Model::Astra),
        ConfigureRefusal::UndeclaredModelRange(ConfigureModel {
            model: Model::Opus,
            native: Native("vendor:unknown:model-id".to_string()),
        }),
    ] {
        let output = Output::ConfigureRefused(refusal);
        let bytes = rkyv::to_bytes::<Error>(&output).unwrap();
        assert_eq!(rkyv::from_bytes::<Output, Error>(&bytes).unwrap(), output);
    }
}

#[cfg(feature = "datom")]
#[test]
fn model_scoped_efforts_and_inspection_have_concrete_datoms() {
    use datom_codec::{Actualizing, Budget, Datomizable, Potential};
    use protos::{Compactable, Protosizable, ReaderBudget};

    let budget = || Budget {
        remaining: 16384,
        reader: ReaderBudget::try_from(16384).unwrap(),
        depth: 0,
        maximum_depth: 1024,
    };
    for (model, effort) in [
        ("Fable", "Fable.Low"),
        ("Opus", "Opus.Max"),
        ("Sonnet", "Sonnet.ExtraHigh"),
        ("Haiku", "Haiku.Medium"),
        ("Astra", "Astra.Ultra"),
        ("Sol", "Sol.Max"),
        ("Luna", "Luna.Low"),
        ("Terra", "Terra.Ultra"),
    ] {
        for change in [
            format!("ModelEffort.{{ {model} {effort} }}"),
            format!("Amend.{{ {{ Psyche core Fable }} Effort.{effort} }}"),
        ] {
            let input = format!("Configure.{change}");
            let parsed = Potential::<Input>::from(input.as_str())
                .actualize(&mut budget())
                .unwrap();
            assert_eq!(parsed.datomize(vec![]).protosize().compact(), input);
        }
    }

    let request = "InspectModelEffort.Astra";
    let parsed = Potential::<Input>::from(request)
        .actualize(&mut budget())
        .unwrap();
    assert_eq!(parsed.datomize(vec![]).protosize().compact(), request);

    let response = Output::ModelEffortInspected(ModelEffortRange {
        model: Model::Astra,
        native: Native("vendor:qualified:model-id".to_string()),
        effort_vector: vec![
            Effort::Astra(AstraEffort::Low),
            Effort::Astra(AstraEffort::Ultra),
        ],
    });
    let text = response.datomize(vec![]).protosize().compact();
    assert!(text.contains("vendor:qualified:model-id"));
    assert!(!text.contains("Default"));
    assert_eq!(
        Potential::<Output>::from(text.as_str())
            .actualize(&mut budget())
            .unwrap(),
        response
    );

    for invalid in ["Fable.Ultra", "Opus.Ultra", "Luna.Ultra", "Astra.Default"] {
        let input = format!("Configure.ModelEffort.{{ Astra {invalid} }}");
        assert!(
            Potential::<Input>::from(input.as_str())
                .actualize(&mut budget())
                .is_err(),
            "{input}"
        );
    }
}
