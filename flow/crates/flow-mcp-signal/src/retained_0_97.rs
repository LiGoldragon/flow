//! Flow 0.97's tagged meta entrance, on the unchanged ordinary 0.90
//! and the retained meta 0.140. Ordinary greetings have not changed.

use super::retained_0_96::retained;

retained!(
    meta,
    "meta",
    meta_signal_flow_140::Input,
    meta_signal_flow_140::Output,
    [
        meta_signal_flow_140::ETHOS,
        signal_flow_090::ETHOS,
        flow_ethos::ETHOS
    ]
);
