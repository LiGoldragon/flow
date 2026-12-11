//! The effort a Matrix held before 0.100: a level typed per model, as the
//! predecessor contract declares it. Its layout is the same in a Matrix 0.97
//! wrote and in one 0.98.4 wrote. Both upgrades cross it to the harness's own
//! spelling, the form an effort now takes; this is the only place the old
//! levels are named.

use ::predecessor_meta_signal_flow as old_meta;

/// A typed effort as the harness spells it: Default stays Default, and each
/// level is the spelling the launch used to carry for it.
pub(super) trait SpellsTypedEffort {
    fn spelled(&self) -> meta_signal_flow::Effort;
}

/// One model's typed level, as the launch spelled it.
trait SpellsLevel {
    fn spelling(&self) -> &'static str;
}

macro_rules! spells_levels {
    ($($level:ident { $($choice:ident => $spelling:literal),+ })+) => {
        $(impl SpellsLevel for old_meta::$level {
            fn spelling(&self) -> &'static str {
                match self {
                    $(Self::$choice => $spelling),+
                }
            }
        })+
    };
}

spells_levels! {
    FableEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max" }
    OpusEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max" }
    SonnetEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max" }
    HaikuEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max" }
    AstraEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra" }
    SolEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra" }
    LunaEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max" }
    TerraEffort { Low => "low", Medium => "medium", High => "high", ExtraHigh => "xhigh", Max => "max", Ultra => "ultra" }
}

impl SpellsTypedEffort for old_meta::Effort {
    fn spelled(&self) -> meta_signal_flow::Effort {
        let spelling = match self {
            Self::Default => return meta_signal_flow::Effort::Default,
            Self::Fable(level) => level.spelling(),
            Self::Opus(level) => level.spelling(),
            Self::Sonnet(level) => level.spelling(),
            Self::Haiku(level) => level.spelling(),
            Self::Astra(level) => level.spelling(),
            Self::Sol(level) => level.spelling(),
            Self::Luna(level) => level.spelling(),
            Self::Terra(level) => level.spelling(),
        };
        meta_signal_flow::Effort::Native(spelling.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{SpellsTypedEffort, old_meta};
    use meta_signal_flow::Effort;

    /// Default stays Default, and a level becomes the spelling the launch
    /// carried for it, whichever model it was typed for.
    #[test]
    fn a_typed_effort_crosses_to_the_spelling_its_launch_carried() {
        assert_eq!(old_meta::Effort::Default.spelled(), Effort::Default);
        for (typed, spelling) in [
            (old_meta::Effort::Fable(old_meta::FableEffort::Low), "low"),
            (
                old_meta::Effort::Opus(old_meta::OpusEffort::Medium),
                "medium",
            ),
            (
                old_meta::Effort::Sonnet(old_meta::SonnetEffort::High),
                "high",
            ),
            (
                old_meta::Effort::Haiku(old_meta::HaikuEffort::ExtraHigh),
                "xhigh",
            ),
            (old_meta::Effort::Luna(old_meta::LunaEffort::Max), "max"),
            (
                old_meta::Effort::Astra(old_meta::AstraEffort::Ultra),
                "ultra",
            ),
            (old_meta::Effort::Sol(old_meta::SolEffort::Ultra), "ultra"),
            (old_meta::Effort::Terra(old_meta::TerraEffort::Low), "low"),
        ] {
            assert_eq!(typed.spelled(), Effort::Native(spelling.into()));
        }
    }
}
